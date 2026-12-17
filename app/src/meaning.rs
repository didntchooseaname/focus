use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use focus_semantic::SemanticIndex;
use focus_view_search::Meaning;
use gpui::{Context, Window};

use crate::shell::Shell;

pub const KEYS: [&str; 4] = [
    "search.semantic",
    "search.semantic_url",
    "search.semantic_model",
    "ai.enabled",
];

const CLOSING_WAIT: Duration = Duration::from_secs(2);

pub struct Running {
    index: Arc<SemanticIndex>,
    cache: PathBuf,
    address: String,
    model: String,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.index.stop();
    }
}

struct Wanted {
    on: bool,
    ai: bool,
    address: String,
    model: String,
}

fn or_default(text: String, default: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        default.to_string()
    } else {
        text.to_string()
    }
}

impl Shell {
    fn wanted_meaning(&self, cx: &Context<Self>) -> Wanted {
        let prefs = self.prefs.read(cx);
        Wanted {
            on: prefs.bool("search.semantic"),
            ai: prefs.bool("ai.enabled"),
            address: or_default(
                prefs.text("search.semantic_url"),
                focus_semantic::DEFAULT_BASE_URL,
            ),
            model: or_default(
                prefs.text("search.semantic_model"),
                focus_semantic::DEFAULT_MODEL,
            ),
        }
    }

    pub fn sync_meaning(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = self.wanted_meaning(cx);
        let source = self.meaning_source(&wanted);
        let address = wanted.address;
        self.search.update(cx, |panel, cx| {
            panel.set_meaning(source, address, window, cx)
        });
    }

    fn meaning_source(&mut self, wanted: &Wanted) -> Meaning {
        let Some(library) = self.library.clone() else {
            self.meaning = None;
            return Meaning::Off;
        };
        if !wanted.on || !wanted.ai {
            self.meaning = None;
            return if wanted.on {
                Meaning::AiOff
            } else {
                Meaning::Off
            };
        }
        let Some(embedder) = focus_ai::embed::Embedder::local(&wanted.address, &wanted.model)
        else {
            self.meaning = None;
            return Meaning::NotLocal;
        };
        let cache = library.cache_dir().to_path_buf();
        let kept = self.meaning.as_ref().is_some_and(|running| {
            running.cache == cache
                && running.address == wanted.address
                && running.model == wanted.model
        });
        if !kept {
            self.meaning = None;
            match SemanticIndex::start(library.vault().clone(), &cache, Arc::new(embedder)) {
                Ok(index) => {
                    self.meaning = Some(Running {
                        index,
                        cache,
                        address: wanted.address.clone(),
                        model: wanted.model.clone(),
                    })
                }
                Err(error) => eprintln!("focus: starting the meaning index: {error}"),
            }
        }
        self.meaning
            .as_ref()
            .map_or(Meaning::Off, |running| Meaning::On(running.index.clone()))
    }

    pub fn close_meaning(&mut self) {
        if let Some(running) = self.meaning.take()
            && !running.index.stop_and_wait(CLOSING_WAIT)
        {
            eprintln!("focus: the meaning index did not stop in time");
        }
    }

    pub fn meaning_vault_event(&self) {
        if let Some(running) = &self.meaning {
            running.index.notes_changed();
        }
    }
}
