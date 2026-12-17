use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
use std::time::{Instant, SystemTime};

use focus_core::{NoteId, NoteMeta, OpenOptions, Vault, VaultError, VaultEvent};
use focus_search::{FuzzyHit, FuzzyScope, SearchIndex};

pub struct Library {
    vault: Arc<Vault>,
    index: Arc<SearchIndex>,
    cache_dir: PathBuf,
    pub open_ms: f32,
    pub history_error: Option<VaultError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadStage {
    Reading,
    Indexing,
}

#[derive(Default)]
pub struct LoadProgress {
    stage: AtomicU8,
    done: AtomicUsize,
    total: AtomicUsize,
}

impl LoadProgress {
    fn report(&self, stage: LoadStage, done: usize, total: usize) {
        self.total.store(total, Ordering::Relaxed);
        self.done.store(done.min(total), Ordering::Relaxed);
        self.stage.store(stage as u8, Ordering::Relaxed);
    }

    pub fn now(&self) -> (LoadStage, usize, usize) {
        let stage = match self.stage.load(Ordering::Relaxed) {
            0 => LoadStage::Reading,
            _ => LoadStage::Indexing,
        };
        (
            stage,
            self.done.load(Ordering::Relaxed),
            self.total.load(Ordering::Relaxed),
        )
    }
}

pub fn attach_ops_history(vault: &Vault) {
    match vault.history() {
        Some(history) => focus_ops::attach_history(history, vault.root()),
        None => focus_ops::detach_history(),
    }
}

impl Library {
    pub fn open(
        root: &Path,
        ignore: Vec<String>,
        external: focus_core::ExternalLinks,
        history: Option<focus_core::HistoryConfig>,
        progress: &Arc<LoadProgress>,
    ) -> anyhow::Result<Library> {
        let cache_dir = focus_core::settings::cache_dir_for(root);
        Library::open_reporting(root, cache_dir, ignore, external, history, progress, true)
    }

    #[cfg(test)]
    pub fn open_in(
        root: &Path,
        cache_dir: PathBuf,
        ignore: Vec<String>,
        external: focus_core::ExternalLinks,
        history: Option<focus_core::HistoryConfig>,
    ) -> anyhow::Result<Library> {
        Library::open_reporting(
            root,
            cache_dir,
            ignore,
            external,
            history,
            &Arc::default(),
            false,
        )
    }

    fn open_reporting(
        root: &Path,
        cache_dir: PathBuf,
        ignore: Vec<String>,
        external: focus_core::ExternalLinks,
        history: Option<focus_core::HistoryConfig>,
        progress: &Arc<LoadProgress>,
        in_background: bool,
    ) -> anyhow::Result<Library> {
        let started = Instant::now();
        if let Some(base) = cache_dir.parent() {
            crate::private::log_failure(base, crate::private::private_dir(base));
        }
        crate::private::log_failure(&cache_dir, crate::private::private_dir(&cache_dir));
        let vault = Vault::open_reporting(
            root,
            OpenOptions {
                cache_dir: cache_dir.clone(),
                ignore,
                watch: true,
            },
            external,
            &|done, total| progress.report(LoadStage::Reading, done, total),
        )?;
        let history_error = history.and_then(|config| {
            vault
                .set_history(&focus_core::settings::history_dir_for(vault.root()), config)
                .err()
        });
        attach_ops_history(&vault);
        let index = if in_background {
            let watched = progress.clone();
            progress.report(LoadStage::Indexing, 0, vault.stats().notes);
            SearchIndex::open_in_background(vault.clone(), &cache_dir, move |step| {
                watched.report(LoadStage::Indexing, step.done, step.total)
            })
        } else {
            SearchIndex::open(vault.clone(), &cache_dir, &|step| {
                progress.report(LoadStage::Indexing, step.done, step.total)
            })?
        };
        Ok(Library {
            vault,
            index,
            cache_dir,
            open_ms: started.elapsed().as_secs_f32() * 1000.,
            history_error,
        })
    }

    pub fn root(&self) -> &Path {
        self.vault.root()
    }
    pub fn name(&self) -> String {
        self.vault.name()
    }
    pub fn note_count(&self) -> usize {
        self.vault.stats().notes
    }
    pub fn note(&self, id: NoteId) -> Option<Arc<NoteMeta>> {
        self.vault.note(id)
    }
    pub fn note_by_path(&self, relative: &Path) -> Option<NoteId> {
        self.vault.note_by_path(relative)
    }
    pub fn absolute(&self, relative: &Path) -> PathBuf {
        self.vault.absolute(relative)
    }
    pub fn fuzzy(
        &self,
        pattern: &str,
        scope: FuzzyScope,
        recent: &[NoteId],
        limit: usize,
    ) -> Vec<FuzzyHit> {
        self.index.fuzzy(pattern, scope, recent, limit)
    }
    pub fn vault(&self) -> &Arc<Vault> {
        &self.vault
    }
    pub fn index(&self) -> &Arc<SearchIndex> {
        &self.index
    }
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    pub fn read(&self, id: NoteId) -> Result<String, VaultError> {
        self.vault.read(id)
    }
    pub fn write(
        &self,
        id: NoteId,
        content: &str,
        expected: Option<SystemTime>,
    ) -> Result<SystemTime, VaultError> {
        self.vault.write(id, content, expected)
    }
    pub fn toggle_task(&self, id: NoteId, line: u32) -> Result<bool, VaultError> {
        self.vault.toggle_task(id, line)
    }
    pub fn persist_index(&self) -> anyhow::Result<()> {
        self.index.persist()
    }

    pub fn events(&self) -> smol::channel::Receiver<VaultEvent> {
        let (tx, rx) = smol::channel::unbounded();
        let source = self.vault.subscribe();
        std::thread::Builder::new()
            .name("focus-vault-events".into())
            .spawn(move || {
                while let Ok(event) = source.recv() {
                    if tx.send_blocking(event).is_err() {
                        break;
                    }
                }
            })
            .map(|_| ())
            .unwrap_or_else(|error| eprintln!("focus: vault event thread: {error}"));
        rx
    }

    pub fn apply(&self, event: &VaultEvent) {
        self.index.apply(event);
    }
}
