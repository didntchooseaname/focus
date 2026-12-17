mod chunk;
mod rank;
mod store;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use focus_ai::embed::{Embedder, Purpose};
use focus_ai::{Cancel, Error};
use focus_core::{NoteId, NoteSummary, Vault};
use parking_lot::{Condvar, Mutex, RwLock};

use store::{Entry, Passage, Stamp, Store};

pub use focus_ai::embed::{DEFAULT_BASE_URL, DEFAULT_MODEL, is_loopback};

const BATCH: usize = 32;
const QUIET: Duration = Duration::from_millis(1200);
const RETRY: Duration = Duration::from_secs(30);
const SAVE_EVERY: Duration = Duration::from_secs(30);
const SNIPPET_CHARS: usize = 240;
const TICK: Duration = Duration::from_millis(50);

pub trait Embed: Send + Sync {
    fn model(&self) -> &str;
    fn embed(
        &self,
        texts: &[String],
        purpose: Purpose,
        cancel: &Cancel,
    ) -> Result<Vec<Vec<f32>>, Error>;
}

impl Embed for Embedder {
    fn model(&self) -> &str {
        Embedder::model(self)
    }

    fn embed(
        &self,
        texts: &[String],
        purpose: Purpose,
        cancel: &Cancel,
    ) -> Result<Vec<Vec<f32>>, Error> {
        Embedder::embed(self, texts, purpose, cancel)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Unreachable,
    Refused(String),
    Unreadable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Loading,
    Indexing { done: usize, total: usize },
    Ready,
    Failed(Failure),
    Stopped,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub notes: usize,
    pub passages: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub note: NoteId,
    pub score: f32,
    pub line: u32,
    pub snippet: String,
}

enum Halt {
    Stop,
    Failed(Failure),
}

fn failure_of(error: Error) -> Halt {
    match error {
        Error::Cancelled => Halt::Stop,
        other => Halt::Failed(Failure::from(other)),
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Failure {
        match error {
            Error::Network(_) => Failure::Unreachable,
            Error::Protocol(detail) => Failure::Unreadable(detail),
            Error::BadRequest { message, .. } => Failure::Refused(message),
            other => Failure::Refused(other.to_string()),
        }
    }
}

struct Prepared {
    key: String,
    stamp: Stamp,
    hash: u64,
    spans: Vec<(u32, u32)>,
    texts: Vec<String>,
}

struct Shared {
    vault: Arc<Vault>,
    embedder: Arc<dyn Embed>,
    cache_path: PathBuf,
    store: RwLock<Store>,
    status: Mutex<Status>,
    generation: AtomicU64,
    dirty: AtomicBool,
    cancel: Cancel,
    nudged: Mutex<bool>,
    wake: Condvar,
    last_query: Mutex<Option<(String, Arc<Vec<f32>>)>>,
}

pub struct SemanticIndex {
    shared: Arc<Shared>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

fn key_of(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn stamp_of(summary: &NoteSummary) -> Stamp {
    Stamp {
        size: summary.size,
        modified: summary.modified,
    }
}

impl SemanticIndex {
    pub fn start(
        vault: Arc<Vault>,
        cache_dir: &Path,
        embedder: Arc<dyn Embed>,
    ) -> std::io::Result<Arc<SemanticIndex>> {
        let model = embedder.model().to_string();
        let shared = Arc::new(Shared {
            vault,
            embedder,
            cache_path: cache_dir.join(store::FILE_NAME),
            store: RwLock::new(Store::new(&model)),
            status: Mutex::new(Status::Loading),
            generation: AtomicU64::new(0),
            dirty: AtomicBool::new(false),
            cancel: Cancel::new(),
            nudged: Mutex::new(false),
            wake: Condvar::new(),
            last_query: Mutex::new(None),
        });
        let worker = shared.clone();
        let handle = std::thread::Builder::new()
            .name("focus-meaning".into())
            .spawn(move || worker.run())?;
        Ok(Arc::new(SemanticIndex {
            shared,
            worker: Mutex::new(Some(handle)),
        }))
    }

    pub fn status(&self) -> Status {
        self.shared.status.lock().clone()
    }

    pub fn generation(&self) -> u64 {
        self.shared.generation.load(Ordering::Relaxed)
    }

    pub fn counts(&self) -> Counts {
        let store = self.shared.store.read();
        Counts {
            notes: store.entries.len(),
            passages: store.passages(),
        }
    }

    pub fn model(&self) -> &str {
        self.shared.embedder.model()
    }

    pub fn notes_changed(&self) {
        self.shared.nudge();
    }

    pub fn retry(&self) {
        self.shared.nudge();
    }

    pub fn stop(&self) {
        self.shared.cancel.cancel();
        let _held = self.shared.nudged.lock();
        self.shared.wake.notify_all();
    }

    pub fn stop_and_wait(&self, limit: Duration) -> bool {
        self.stop();
        let Some(handle) = self.worker.lock().take() else {
            return true;
        };
        let until = Instant::now() + limit;
        while !handle.is_finished() {
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(TICK.min(until - Instant::now()));
        }
        handle.join().is_ok()
    }

    pub fn search(&self, query: &str, limit: usize, cancel: &Cancel) -> Result<Vec<Hit>, Failure> {
        let query = query.trim();
        if query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let Some(vector) = self.query_vector(query, cancel)? else {
            return Ok(Vec::new());
        };
        let ranked = rank::best(&self.shared.store.read(), &vector, limit);
        let vault = &self.shared.vault;
        Ok(ranked
            .into_iter()
            .filter_map(|ranked| {
                let note = vault.note_by_path(Path::new(&ranked.key))?;
                let snippet = vault
                    .read(note)
                    .map(|text| snippet(&text, ranked.start, ranked.end))
                    .unwrap_or_default();
                Some(Hit {
                    note,
                    score: ranked.score,
                    line: ranked.start,
                    snippet,
                })
            })
            .collect())
    }

    fn query_vector(&self, query: &str, cancel: &Cancel) -> Result<Option<Arc<Vec<f32>>>, Failure> {
        if let Some((text, vector)) = self.shared.last_query.lock().as_ref()
            && text == query
        {
            return Ok(Some(vector.clone()));
        }
        let vectors = match self
            .shared
            .embedder
            .embed(&[query.to_string()], Purpose::Query, cancel)
        {
            Ok(vectors) => vectors,
            Err(Error::Cancelled) => return Ok(None),
            Err(error) => return Err(Failure::from(error)),
        };
        let vector = vectors
            .first()
            .and_then(|v| store::normalized(v))
            .ok_or_else(|| Failure::Unreadable("empty query vector".into()))?;
        let vector = Arc::new(vector);
        *self.shared.last_query.lock() = Some((query.to_string(), vector.clone()));
        Ok(Some(vector))
    }
}

impl Drop for SemanticIndex {
    fn drop(&mut self) {
        self.stop();
    }
}

fn snippet(text: &str, start: u32, end: u32) -> String {
    let lines: Vec<&str> = text
        .lines()
        .skip(start as usize)
        .take((end - start) as usize + 1)
        .collect();
    let leading = lines
        .iter()
        .take_while(|line| line.trim().is_empty() || chunk::heading_text(line).is_some())
        .count();
    let shown = if leading < lines.len() {
        &lines[leading..]
    } else {
        &lines[..]
    };
    let mut out = String::new();
    let mut chars = 0;
    for line in shown {
        let line = chunk::heading_text(line).unwrap_or(line);
        for word in line.split_whitespace() {
            if chars >= SNIPPET_CHARS {
                return out;
            }
            if !out.is_empty() {
                out.push(' ');
                chars += 1;
            }
            out.push_str(word);
            chars += word.chars().count();
        }
    }
    out
}

impl Shared {
    fn nudge(&self) {
        *self.nudged.lock() = true;
        self.wake.notify_all();
    }

    fn set_status(&self, status: Status) {
        *self.status.lock() = status;
    }

    fn stopped(&self) -> bool {
        self.cancel.is_cancelled()
    }

    fn run(self: Arc<Self>) {
        let root = self.vault.root().to_path_buf();
        if let Some(found) = Store::read(&self.cache_path, &root, self.embedder.model()) {
            *self.store.write() = found;
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
        while !self.stopped() {
            let failed = match self.pass() {
                Ok(()) => {
                    self.set_status(Status::Ready);
                    false
                }
                Err(Halt::Stop) => break,
                Err(Halt::Failed(failure)) => {
                    self.set_status(Status::Failed(failure));
                    true
                }
            };
            self.save();
            if !self.wait_for_nudge(failed.then_some(RETRY)) {
                continue;
            }
            self.settle();
        }
        self.save();
        self.set_status(Status::Stopped);
    }

    fn wait_for_nudge(&self, limit: Option<Duration>) -> bool {
        let until = limit.map(|l| Instant::now() + l);
        let mut nudged = self.nudged.lock();
        while !*nudged && !self.stopped() {
            match until {
                Some(until) if Instant::now() >= until => return false,
                Some(until) => {
                    self.wake.wait_until(&mut nudged, until);
                }
                None => self.wake.wait(&mut nudged),
            }
        }
        *nudged = false;
        true
    }

    fn settle(&self) {
        let mut quiet_since = Instant::now();
        while !self.stopped() && quiet_since.elapsed() < QUIET {
            std::thread::sleep(TICK);
            let mut nudged = self.nudged.lock();
            if std::mem::take(&mut *nudged) {
                quiet_since = Instant::now();
            }
        }
    }

    fn save(&self) {
        if !self.dirty.swap(false, Ordering::Relaxed) {
            return;
        }
        let root = self.vault.root().to_path_buf();
        if let Err(error) = self.store.read().write(&self.cache_path, &root) {
            self.dirty.store(true, Ordering::Relaxed);
            eprintln!(
                "focus: writing the meaning index {}: {error}",
                self.cache_path.display()
            );
        }
    }

    fn changed(&self) {
        self.dirty.store(true, Ordering::Relaxed);
        self.generation.fetch_add(1, Ordering::Relaxed);
    }

    fn pass(&self) -> Result<(), Halt> {
        let summaries = self.vault.summaries();
        let live: std::collections::HashSet<String> =
            summaries.iter().map(|s| key_of(&s.path)).collect();
        let dropped = {
            let mut store = self.store.write();
            let before = store.entries.len();
            store.entries.retain(|key, _| live.contains(key));
            before != store.entries.len()
        };
        if dropped {
            self.changed();
        }
        let mut todo: Vec<&NoteSummary> = {
            let store = self.store.read();
            summaries
                .iter()
                .filter(|s| {
                    store
                        .entries
                        .get(&key_of(&s.path))
                        .is_none_or(|e| e.stamp != stamp_of(s))
                })
                .collect()
        };
        if todo.is_empty() {
            return Ok(());
        }
        todo.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
        let total = todo.len();
        let mut done = 0;
        let mut saved_at = Instant::now();
        let mut pending: Vec<Prepared> = Vec::new();
        self.set_status(Status::Indexing { done, total });
        for summary in todo {
            if self.stopped() {
                return Err(Halt::Stop);
            }
            match self.prepare(summary) {
                Some(prepared) => pending.push(prepared),
                None => done += 1,
            }
            if pending.iter().map(|p| p.texts.len()).sum::<usize>() >= BATCH {
                done += self.embed_pending(&mut pending)?;
            }
            self.set_status(Status::Indexing { done, total });
            if saved_at.elapsed() >= SAVE_EVERY {
                self.save();
                saved_at = Instant::now();
            }
        }
        self.embed_pending(&mut pending)?;
        Ok(())
    }

    fn prepare(&self, summary: &NoteSummary) -> Option<Prepared> {
        let key = key_of(&summary.path);
        let stamp = stamp_of(summary);
        let Ok(text) = self.vault.read(summary.id) else {
            self.insert(vec![(
                key,
                Entry {
                    stamp,
                    hash: 0,
                    passages: Vec::new(),
                },
            )]);
            return None;
        };
        let hash = store::content_hash(&text);
        let unchanged = {
            let mut store = self.store.write();
            match store.entries.get_mut(&key) {
                Some(entry) if entry.hash == hash => {
                    entry.stamp = stamp;
                    true
                }
                _ => false,
            }
        };
        if unchanged {
            self.dirty.store(true, Ordering::Relaxed);
            return None;
        }
        let mut chunks = chunk::chunks(&text);
        if chunks.is_empty() {
            chunks.push(chunk::Chunk {
                start: 0,
                end: 0,
                heading: String::new(),
                text: String::new(),
            });
        }
        let (spans, texts) = chunks
            .iter()
            .map(|c| ((c.start, c.end), chunk::passage(&summary.title, c)))
            .filter(|(_, text)| !text.is_empty())
            .unzip();
        Some(Prepared {
            key,
            stamp,
            hash,
            spans,
            texts,
        })
    }

    fn embed_pending(&self, pending: &mut Vec<Prepared>) -> Result<usize, Halt> {
        let texts: Vec<String> = pending.iter().flat_map(|p| p.texts.clone()).collect();
        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(BATCH) {
            if self.stopped() {
                return Err(Halt::Stop);
            }
            let embedded = self
                .embedder
                .embed(batch, Purpose::Document, &self.cancel)
                .map_err(failure_of)?;
            vectors.extend(embedded);
        }
        let mut vectors = vectors.into_iter();
        let count = pending.len();
        let mut entries = Vec::with_capacity(count);
        for prepared in pending.drain(..) {
            let passages: Vec<Passage> = prepared
                .spans
                .iter()
                .zip(vectors.by_ref())
                .filter_map(|(&(start, end), vector)| {
                    let (scale, values) = store::quantize(&vector)?;
                    Some(Passage {
                        start,
                        end,
                        scale,
                        values,
                    })
                })
                .collect();
            entries.push((
                prepared.key,
                Entry {
                    stamp: prepared.stamp,
                    hash: prepared.hash,
                    passages,
                },
            ));
        }
        self.insert(entries);
        Ok(count)
    }

    fn insert(&self, entries: Vec<(String, Entry)>) {
        let mut store = self.store.write();
        for (key, entry) in entries {
            let dimensions = entry.passages.first().map_or(0, |p| p.values.len());
            if dimensions > 0 && dimensions != store.dimensions {
                if !store.entries.is_empty() {
                    store.entries.clear();
                    *self.nudged.lock() = true;
                }
                store.dimensions = dimensions;
            }
            store.entries.insert(key, entry);
        }
        drop(store);
        self.changed();
    }
}

#[cfg(test)]
mod tests;
