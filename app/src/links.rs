use std::sync::Arc;

use focus_core::{Backlink, LinkTarget, NoteId, OutLink};
use gpui::{AppContext as _, Context, ListAlignment, ListState, Task, px};

use crate::shell::Shell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkCounts {
    asked: (NoteId, u64),
    pub backlinks: usize,
    pub broken: usize,
}

pub struct NoteLinks {
    pub backlinks: Vec<Backlink>,
    pub outgoing: Vec<(OutLink, LinkTarget)>,
}

/// One row of the links panel. Rows of one kind have one height, so the list measures them
/// again only when the rows change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkRow {
    Backlinks(usize),
    Backlink(usize),
    Unlinked,
    Mention { hit: usize, at: usize, nth: usize },
    Remark(String),
    Outgoing(usize),
    Target(usize),
}

pub struct Links {
    counts: Option<LinkCounts>,
    found: Option<Arc<NoteLinks>>,
    asked: Option<(NoteId, u64)>,
    _search: Option<Task<()>>,
    list: ListState,
    listed: (Option<NoteId>, Arc<[LinkRow]>),
}

impl Default for Links {
    fn default() -> Self {
        Links {
            counts: None,
            found: None,
            asked: None,
            _search: None,
            list: ListState::new(0, ListAlignment::Top, px(200.)).measure_all(),
            listed: (None, Arc::new([])),
        }
    }
}

impl Links {
    /// Lists these rows. The panel stays where it was scrolled while it shows one note.
    pub fn list(&mut self, note: NoteId, rows: Vec<LinkRow>) -> (ListState, Arc<[LinkRow]>) {
        let same_note = self.listed.0 == Some(note);
        if !same_note || *self.listed.1 != rows[..] {
            let top = self.list.logical_scroll_top();
            self.list.reset(rows.len());
            if same_note {
                self.list.scroll_to(top);
            }
            self.listed = (Some(note), rows.into());
        }
        (self.list.clone(), self.listed.1.clone())
    }
}

impl Shell {
    pub fn link_counts(&mut self, note: NoteId) -> Option<LinkCounts> {
        let vault = self.library.as_ref()?.vault();
        let asked = (note, vault.revision());
        if let Some(counts) = self.links.counts.filter(|counts| counts.asked == asked) {
            return Some(counts);
        }
        let broken = vault
            .links_of(note)
            .iter()
            .filter(|(_, target)| matches!(target, LinkTarget::Unresolved))
            .count();
        let counts = LinkCounts {
            asked,
            backlinks: vault.backlink_count(note),
            broken,
        };
        self.links.counts = Some(counts);
        Some(counts)
    }

    /// The links of a note, read from its neighbours in the background. Until they are
    /// there, the ones found last stay, so the panel does not blink between two notes.
    pub fn note_links(&mut self, note: NoteId, cx: &mut Context<Self>) -> Option<Arc<NoteLinks>> {
        let vault = self.library.as_ref()?.vault().clone();
        let asked = (note, vault.revision());
        if self.links.asked != Some(asked) {
            self.links.asked = Some(asked);
            let read = cx.background_spawn(async move {
                NoteLinks {
                    backlinks: vault.backlinks(note),
                    outgoing: vault.links_of(note),
                }
            });
            self.links._search = Some(cx.spawn(async move |this, cx| {
                let found = read.await;
                let _ = this.update(cx, |this, cx| {
                    this.links.found = Some(Arc::new(found));
                    cx.notify();
                });
            }));
        }
        self.links.found.clone()
    }
}
