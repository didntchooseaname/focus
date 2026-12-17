use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use focus_core::{HistoryKind, NoteId, Vault};
use focus_history::{Block, Sides, Take};

use super::{CONTEXT, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Half {
    pub number: usize,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeRow {
    Line {
        block: Option<usize>,
        first: bool,
        left: Option<Half>,
        right: Option<Half>,
    },
    Fold(usize),
}

#[derive(Debug, Clone)]
pub struct Merge {
    pub copy: NoteId,
    pub copy_path: Arc<Path>,
    pub sides: Sides,
    pub takes: Vec<Take>,
    pub rows: Vec<MergeRow>,
    pub expected: SystemTime,
    current: String,
}

impl Merge {
    pub fn new(
        copy: NoteId,
        copy_path: Arc<Path>,
        current: &str,
        theirs: &str,
        expected: SystemTime,
    ) -> Merge {
        let sides = Sides::new(current, theirs);
        let rows = merge_rows(&sides, CONTEXT);
        Merge {
            copy,
            copy_path,
            takes: vec![Take::Left; sides.differences()],
            sides,
            rows,
            expected,
            current: current.to_string(),
        }
    }

    pub fn differences(&self) -> usize {
        self.takes.len()
    }

    pub fn take(&mut self, block: usize, take: Take) {
        if let Some(slot) = self.takes.get_mut(block) {
            *slot = take;
        }
    }

    pub fn take_all(&mut self, take: Take) {
        self.takes.fill(take);
    }

    pub fn from_copy(&self) -> usize {
        self.takes.iter().filter(|t| t.keeps_right()).count()
    }

    pub fn text(&self) -> String {
        self.sides.merged(&self.takes)
    }

    pub fn changes_note(&self) -> bool {
        self.text() != self.current
    }

    pub fn first_row(&self, block: usize) -> Option<usize> {
        self.rows.iter().position(
            |row| matches!(row, MergeRow::Line { block: Some(b), first: true, .. } if *b == block),
        )
    }
}

fn half(lines: &[String], at: usize) -> Option<Half> {
    lines.get(at).map(|line| Half {
        number: at + 1,
        text: line.trim_end_matches(['\n', '\r']).to_string(),
    })
}

pub fn merge_rows(sides: &Sides, context: usize) -> Vec<MergeRow> {
    let mut rows = Vec::new();
    let mut differing = 0;
    let last = sides.blocks.len().saturating_sub(1);
    for (index, block) in sides.blocks.iter().enumerate() {
        let (left, right) = (block.left(), block.right());
        match block {
            Block::Differ { .. } => {
                let height = left.len().max(right.len());
                let at = |range: &std::ops::Range<usize>, lines: &[String], k: usize| {
                    if k < range.len() {
                        half(lines, range.start + k)
                    } else {
                        None
                    }
                };
                rows.extend((0..height).map(|k| MergeRow::Line {
                    block: Some(differing),
                    first: k == 0,
                    left: at(&left, &sides.left, k),
                    right: at(&right, &sides.right, k),
                }));
                differing += 1;
            }
            Block::Same { .. } => {
                let len = left.len();
                let head = if index == 0 { 0 } else { context };
                let tail = if index == last { 0 } else { context };
                let line = |k: usize| MergeRow::Line {
                    block: None,
                    first: false,
                    left: half(&sides.left, left.start + k),
                    right: half(&sides.right, right.start + k),
                };
                if head + tail + 1 >= len {
                    rows.extend((0..len).map(line));
                } else {
                    rows.extend((0..head).map(line));
                    rows.push(MergeRow::Fold(len - head - tail));
                    rows.extend((len - tail..len).map(line));
                }
            }
        }
    }
    rows
}

pub fn save_merge(
    vault: &Vault,
    note: NoteId,
    text: &str,
    expected: SystemTime,
) -> Result<SystemTime> {
    if vault.note(note).is_none() {
        return Err(Error::UnknownNote);
    }
    Ok(vault.write_with(note, text, Some(expected), HistoryKind::Restore)?)
}
