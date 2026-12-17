use std::path::PathBuf;
use std::sync::Arc;

use focus_core::{NoteId, Vault, VaultError};
use focus_history::Take;
use focus_i18n::{Arg, t as tr, t_args};
use focus_kit::{
    ActiveTokens, Button, ButtonKind, Chip, Dir, ErrorCard, Flow as _, Icon, Tokens, Tone, Type,
    ellipsis, hatch, size,
};
use gpui::{
    AnyElement, AppContext as _, Context, EventEmitter, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, Render, ScrollStrategy, SharedString,
    StatefulInteractiveElement, Styled, Task, UniformListScrollHandle, Window, div,
    prelude::FluentBuilder, px, uniform_list,
};

use crate::model::{self, Error, Half, Merge, MergeRow};

const ROW: f32 = 22.;
const GUTTER: f32 = 76.;
const NUMBER: f32 = 40.;
const MINI: f32 = 18.;

#[derive(Debug, Clone, PartialEq)]
pub enum MergeEvent {
    Close,
    Saved { path: PathBuf },
    Trash { path: PathBuf },
    Notify { tone: Tone, text: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Choosing,
    Saving,
    Saved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Note,
    Copy,
}

impl Side {
    fn take(self) -> Take {
        match self {
            Side::Note => Take::Left,
            Side::Copy => Take::Right,
        }
    }
}

pub struct MergeView {
    vault: Arc<Vault>,
    note: NoteId,
    merge: Merge,
    label: String,
    selected: usize,
    stage: Stage,
    problem: Option<SharedString>,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    save_task: Option<Task<()>>,
}

impl EventEmitter<MergeEvent> for MergeView {}

impl MergeView {
    pub fn new(
        vault: Arc<Vault>,
        note: NoteId,
        merge: Merge,
        label: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let view = MergeView {
            vault,
            note,
            merge,
            label,
            selected: 0,
            stage: Stage::Choosing,
            problem: None,
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            save_task: None,
        };
        window.focus(&view.focus, cx);
        view
    }

    pub fn merge(&self) -> &Merge {
        &self.merge
    }

    pub fn busy(&self) -> bool {
        self.save_task.is_some()
    }

    pub fn saved(&self) -> bool {
        self.stage == Stage::Saved
    }

    pub fn take(&mut self, block: usize, take: Take, cx: &mut Context<Self>) {
        if self.stage != Stage::Choosing || block >= self.merge.differences() {
            return;
        }
        self.merge.take(block, take);
        self.selected = block;
        self.problem = None;
        cx.notify();
    }

    pub fn take_all(&mut self, take: Take, cx: &mut Context<Self>) {
        if self.stage != Stage::Choosing {
            return;
        }
        self.merge.take_all(take);
        self.problem = None;
        cx.notify();
    }

    fn select(&mut self, block: usize, cx: &mut Context<Self>) {
        let count = self.merge.differences();
        if count == 0 {
            return;
        }
        self.selected = block.min(count - 1);
        if let Some(row) = self.merge.first_row(self.selected) {
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
        cx.notify();
    }

    fn take_visual(&mut self, left: bool, cx: &mut Context<Self>) {
        let side = if left != Dir::current().rtl {
            Side::Note
        } else {
            Side::Copy
        };
        self.take(self.selected, side.take(), cx);
    }

    pub fn save(&mut self, cx: &mut Context<Self>) {
        if self.stage != Stage::Choosing || !self.merge.changes_note() {
            return;
        }
        self.stage = Stage::Saving;
        self.problem = None;
        let vault = self.vault.clone();
        let note = self.note;
        let text = self.merge.text();
        let expected = self.merge.expected;
        let task =
            cx.background_spawn(async move { model::save_merge(&vault, note, &text, expected) });
        self.save_task = Some(cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.save_task = None;
                match result {
                    Ok(_) => {
                        this.stage = Stage::Saved;
                        if let Some(meta) = this.vault.note(this.note) {
                            cx.emit(MergeEvent::Saved {
                                path: meta.path.to_path_buf(),
                            });
                        }
                        cx.emit(MergeEvent::Notify {
                            tone: Tone::Ok,
                            text: tr("history-merge-saved"),
                        });
                    }
                    Err(error) => {
                        this.stage = Stage::Choosing;
                        this.problem = Some(refusal(&error).into());
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub fn trash(&mut self, cx: &mut Context<Self>) {
        if self.stage == Stage::Saved {
            cx.emit(MergeEvent::Trash {
                path: self.merge.copy_path.to_path_buf(),
            });
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.stage != Stage::Saving {
            cx.emit(MergeEvent::Close);
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.modified() {
            return;
        }
        match keystroke.key.as_str() {
            "escape" => self.close(cx),
            "enter" if self.stage == Stage::Saved => self.trash(cx),
            "enter" => self.save(cx),
            "up" => self.select(self.selected.saturating_sub(1), cx),
            "down" => self.select(self.selected + 1, cx),
            "left" => self.take_visual(true, cx),
            "right" => self.take_visual(false, cx),
            "b" => self.take(self.selected, Take::Both, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn head(&self, t: &Tokens, cx: &mut Context<Self>) -> AnyElement {
        let choosing = self.stage == Stage::Choosing;
        div()
            .flow_row()
            .flex_none()
            .items_center()
            .gap(size::S2)
            .h(px(56.))
            .px(size::S4)
            .border_b_1()
            .border_color(t.line)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .ui_strong()
                            .text_color(t.ink)
                            .child(ellipsis(tr("history-merge-title"))),
                    )
                    .child(
                        div()
                            .flex()
                            .ui_xs()
                            .text_color(t.ink_3)
                            .child(ellipsis(self.label.clone())),
                    ),
            )
            .child(
                Button::new("history-merge-all-note", tr("history-merge-all-note"))
                    .disabled(!choosing)
                    .on_click(cx.listener(|this, _, _, cx| this.take_all(Take::Left, cx))),
            )
            .child(
                Button::new("history-merge-all-copy", tr("history-merge-all-copy"))
                    .disabled(!choosing)
                    .on_click(cx.listener(|this, _, _, cx| this.take_all(Take::Right, cx))),
            )
            .into_any_element()
    }

    fn columns(&self, t: &Tokens) -> AnyElement {
        let name = |side: Side| -> String {
            match side {
                Side::Note => self
                    .vault
                    .note(self.note)
                    .map(|meta| meta.path.display().to_string())
                    .unwrap_or_default(),
                Side::Copy => self.merge.copy_path.display().to_string(),
            }
        };
        let title = |side: Side, key: &str| {
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap(size::S2)
                .flow_row()
                .items_center()
                .pad_start(px(NUMBER) + size::S2)
                .child(div().flex_none().ui_xs().text_color(t.ink_2).child(tr(key)))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .mono_sm()
                        .text_color(t.ink_3)
                        .child(ellipsis(name(side))),
                )
        };
        div()
            .flow_row()
            .flex_none()
            .h(px(28.))
            .border_b_1()
            .border_color(t.line)
            .bg(t.card_2)
            .child(title(Side::Note, "history-merge-note"))
            .child(div().flex_none().w(px(GUTTER)))
            .child(title(Side::Copy, "history-merge-copy"))
            .into_any_element()
    }

    fn half(
        &self,
        index: usize,
        side: Side,
        half: Option<&Half>,
        block: Option<usize>,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let kept = block.map(|b| {
            let take = self.merge.takes[b];
            match side {
                Side::Note => take.keeps_left(),
                Side::Copy => take.keeps_right(),
            }
        });
        let id = match side {
            Side::Note => ("history-merge-note-line", index),
            Side::Copy => ("history-merge-copy-line", index),
        };
        let choosing = self.stage == Stage::Choosing;
        div()
            .id(id)
            .relative()
            .flow_row()
            .flex_1()
            .min_w_0()
            .h_full()
            .items_center()
            .when(kept == Some(true), |this| this.bg(t.ok.opacity(0.14)))
            .when(kept == Some(false), |this| this.bg(t.danger.opacity(0.07)))
            .when_some(block.filter(|_| choosing), |this, block| {
                this.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.take(block, side.take(), cx)))
            })
            .map(|this| match half {
                Some(half) => this
                    .child(
                        div()
                            .flex_none()
                            .w(px(NUMBER))
                            .pad_end(size::S2)
                            .text_end()
                            .mono_sm()
                            .text_color(t.ink_3)
                            .child(half.number.to_string()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .pad_end(size::S3)
                            .mono_sm()
                            .text_color(if kept == Some(false) {
                                t.ink_3
                            } else {
                                t.ink_body
                            })
                            .when(kept == Some(false), |this| this.line_through())
                            .child(ellipsis(half.text.clone())),
                    ),
                None if block.is_some() => this.child(hatch()),
                None => this,
            })
            .into_any_element()
    }

    fn mini(
        &self,
        block: usize,
        take: Take,
        icon: Icon,
        label: String,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = self.merge.takes[block] == take;
        let id = match take {
            Take::Left => ("history-merge-take-note", block),
            Take::Right => ("history-merge-take-copy", block),
            Take::Both => ("history-merge-take-both", block),
        };
        let hover = t.card_3;
        let label: SharedString = label.into();
        div()
            .id(id)
            .size(px(MINI))
            .flex()
            .items_center()
            .justify_center()
            .rounded(size::RADIUS)
            .cursor_pointer()
            .when(on, |this| this.bg(t.card_3).text_color(t.ink))
            .when(!on, |this| this.text_color(t.ink_3))
            .hover(move |style| style.bg(hover))
            .tooltip(move |_, cx| focus_kit::tooltip::Tooltip::view(label.clone(), None, cx))
            .on_click(cx.listener(move |this, _, _, cx| this.take(block, take, cx)))
            .child(focus_kit::icon(icon, size::ICON_SMALL))
            .into_any_element()
    }

    fn gutter(
        &self,
        block: Option<usize>,
        first: bool,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let dir = Dir::current();
        let (toward_note, toward_copy) = if dir.rtl {
            (Icon::CHEVRON_RIGHT, Icon::CHEVRON_LEFT)
        } else {
            (Icon::CHEVRON_LEFT, Icon::CHEVRON_RIGHT)
        };
        let selected = block == Some(self.selected);
        div()
            .relative()
            .flow_row()
            .flex_none()
            .w(px(GUTTER))
            .h_full()
            .items_center()
            .justify_center()
            .gap(px(2.))
            .when(block.is_some(), |this| this.bg(t.card_2))
            .when(selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(px(2.))
                        .bg(t.ink)
                        .start_at(px(0.)),
                )
            })
            .when_some(
                block.filter(|_| first && self.stage == Stage::Choosing),
                |this, block| {
                    this.child(self.mini(
                        block,
                        Take::Left,
                        toward_note,
                        tr("history-merge-take-note"),
                        t,
                        cx,
                    ))
                    .child(self.mini(
                        block,
                        Take::Both,
                        Icon::PLUS,
                        tr("history-merge-take-both"),
                        t,
                        cx,
                    ))
                    .child(self.mini(
                        block,
                        Take::Right,
                        toward_copy,
                        tr("history-merge-take-copy"),
                        t,
                        cx,
                    ))
                },
            )
            .into_any_element()
    }

    fn row(&self, index: usize, t: &Tokens, cx: &mut Context<Self>) -> AnyElement {
        let base = div().h(px(ROW)).w_full();
        match &self.merge.rows[index] {
            MergeRow::Fold(count) => base
                .flow_row()
                .items_center()
                .justify_center()
                .bg(t.card_2)
                .ui_xs()
                .text_color(t.ink_3)
                .child(t_args(
                    "history-folded",
                    &[("count", Arg::Int(*count as i64))],
                ))
                .into_any_element(),
            MergeRow::Line {
                block,
                first,
                left,
                right,
            } => base
                .flow_row()
                .child(self.half(index, Side::Note, left.as_ref(), *block, t, cx))
                .child(self.gutter(*block, *first, t, cx))
                .child(self.half(index, Side::Copy, right.as_ref(), *block, t, cx))
                .into_any_element(),
        }
    }

    fn foot(&self, t: &Tokens, cx: &mut Context<Self>) -> AnyElement {
        let bar = div()
            .flow_row()
            .flex_none()
            .items_center()
            .gap(size::S2)
            .h(px(56.))
            .px(size::S4)
            .border_t_1()
            .border_color(t.line);
        if self.stage == Stage::Saved {
            return bar
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .ui()
                        .text_color(t.ink_2)
                        .child(ellipsis(tr("history-merge-trash-offer"))),
                )
                .child(
                    Button::new("history-merge-keep", tr("history-merge-keep"))
                        .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                )
                .child(
                    Button::new("history-merge-trash", tr("history-merge-trash"))
                        .kind(ButtonKind::Danger)
                        .icon(Icon::TRASH)
                        .on_click(cx.listener(|this, _, _, cx| this.trash(cx))),
                )
                .into_any_element();
        }
        let saving = self.stage == Stage::Saving;
        bar.child(
            div()
                .flow_row()
                .flex_1()
                .min_w_0()
                .gap(size::S2)
                .child(
                    Chip::new()
                        .value(focus_i18n::format_number(self.merge.differences() as i64))
                        .key(tr("history-merge-blocks")),
                )
                .child(
                    Chip::new()
                        .value(focus_i18n::format_number(self.merge.from_copy() as i64))
                        .key(tr("history-merge-from-copy")),
                )
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_w_0()
                        .items_center()
                        .ui_xs()
                        .text_color(t.ink_3)
                        .child(ellipsis(tr("history-merge-keys"))),
                ),
        )
        .child(
            Button::new("history-merge-cancel", tr("history-merge-cancel"))
                .disabled(saving)
                .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
        )
        .child(
            Button::new("history-merge-save", tr("history-merge-save"))
                .kind(ButtonKind::Primary)
                .icon(Icon::CHECK)
                .disabled(saving || !self.merge.changes_note())
                .on_click(cx.listener(|this, _, _, cx| this.save(cx))),
        )
        .into_any_element()
    }
}

fn refusal(error: &Error) -> String {
    match error {
        Error::Vault(VaultError::Conflict(_)) => tr("history-merge-conflict"),
        other => crate::dialog::error_text(other),
    }
}

impl Render for MergeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = *cx.tokens();
        focus_kit::keyboard::name_focus(&self.focus, "history-merge", cx);
        div()
            .id("history-merge")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(self.head(&t, cx))
            .child(self.columns(&t))
            .when_some(self.problem.clone(), |this, problem| {
                this.child(
                    div()
                        .flex_none()
                        .p(size::S3)
                        .border_b_1()
                        .border_color(t.line)
                        .child(ErrorCard::new(problem)),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .bg(t.bg_2)
                    .child(
                        uniform_list(
                            "history-merge-rows",
                            self.merge.rows.len(),
                            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                                range.map(|i| this.row(i, &t, cx)).collect()
                            }),
                        )
                        .size_full()
                        .track_scroll(&self.scroll),
                    )
                    .child(focus_kit::scrollbar(
                        "history-merge-scrollbar",
                        self.scroll.clone(),
                    )),
            )
            .child(self.foot(&t, cx))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_key_the_merge_cites_exists_in_the_four_languages() {
        let source = include_str!("merge_view.rs");
        let elements = [
            "history-merge-note-line",
            "history-merge-copy-line",
            "history-merge-rows",
            "history-merge-scrollbar",
        ];
        let mut cited = 0;
        for piece in source.split('"') {
            let key = piece.starts_with("history-")
                && !piece.ends_with('-')
                && piece
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
            if !key || elements.contains(&piece) || piece == "history-merge" {
                continue;
            }
            cited += 1;
            for code in ["en", "fr", "ar", "zh-CN"] {
                assert!(
                    focus_i18n::audit::embedded(code)
                        .messages
                        .contains_key(piece),
                    "{code} lacks {piece}"
                );
            }
        }
        assert!(cited >= 15, "only {cited} keys found");
    }
}
