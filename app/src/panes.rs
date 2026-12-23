use std::sync::Arc;

use focus_core::{LinkTarget, NoteId};
use focus_kit::Flow as _;
use focus_kit::{ActiveTokens, Button, Icon, IconButton, Tokens, TreeRow, Type, size};
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px,
};
use gpui_base::motion::TransitionState;

mod mentions;
mod queries;

pub(crate) use mentions::open_unlinked_mentions;

use crate::editor::ViewMode;
use crate::library::Library;
use crate::links::{LinkRow, NoteLinks};
use crate::pieces::kept;
use crate::settings::schema::Section;
use crate::shell::{BottomTab, Edge, LeftTab, RightTab, Shell};

pub fn empty_state(t: &Tokens, text: impl Into<SharedString>) -> Div {
    let text: SharedString = text.into();
    div()
        .px(size::S4)
        .py(size::S3)
        .ui_sm()
        .text_color(t.ink_3)
        .child(text)
}

/// A row of the links panel over the line of text it was found in.
fn with_excerpt(row: TreeRow, excerpt: String, t: &Tokens) -> AnyElement {
    div()
        .w_full()
        .child(row)
        .child(
            div()
                .pad_start(px(42.))
                .pad_end(size::S3)
                .pb(size::S1)
                .ui_sm()
                .text_color(t.ink_3)
                .child(focus_kit::ellipsis(excerpt)),
        )
        .into_any_element()
}

fn header(t: &Tokens) -> Div {
    div()
        .relative()
        .flow_row()
        .flex_none()
        .items_center()
        .h(size::SIDEBAR_HEADER)
        .child(
            div()
                .absolute()
                .start_at(px(0.))
                .end_at(px(0.))
                .bottom_0()
                .h(px(1.))
                .bg(t.line),
        )
}

fn prop_text(value: &focus_core::PropValue) -> String {
    use focus_core::PropValue::*;
    match value {
        Null => String::new(),
        Bool(b) => b.to_string(),
        Number(n) => n.to_string(),
        Text(t) => t.clone(),
        List(items) => items
            .iter()
            .map(prop_text)
            .collect::<Vec<_>>()
            .join(&focus_i18n::t("fmt-list-separator")),
        Map(entries) => entries
            .iter()
            .map(|(k, v)| format!("{k}: {}", prop_text(v)))
            .collect::<Vec<_>>()
            .join(&focus_i18n::t("fmt-list-separator")),
    }
}

fn active_bar(t: &Tokens) -> Div {
    div()
        .absolute()
        .start_at(px(0.))
        .end_at(px(0.))
        .bottom_0()
        .h(px(1.))
        .bg(t.ink)
}

fn strip_keys(
    bottom: bool,
    cx: &mut Context<Shell>,
) -> impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static {
    cx.listener(
        move |this: &mut Shell, event: &gpui::KeyDownEvent, window, cx| {
            let keys = &event.keystroke;
            if keys.modifiers.modified() {
                return;
            }
            let rtl = focus_kit::Dir::current().rtl;
            match keys.key.as_str() {
                "right" => this.step_strip(bottom, !rtl, cx),
                "left" => this.step_strip(bottom, rtl, cx),
                "down" | "enter" => this.enter_strip(bottom, window, cx),
                _ => return,
            }
            cx.stop_propagation();
        },
    )
}

fn focus_ring(t: &Tokens) -> Div {
    div().absolute().inset_0().border_1().border_color(t.ink)
}

fn text_tab(
    t: &Tokens,
    id: impl Into<ElementId>,
    label: String,
    (active, focused): (bool, bool),
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let tip: SharedString = label.clone().into();
    div()
        .id(id)
        .relative()
        .flow_row()
        .items_center()
        .h_full()
        .flex_shrink_1()
        .min_w_0()
        .px(size::S2)
        .ui()
        .text_color(if active { t.ink } else { t.ink_2 })
        .cursor_pointer()
        .hover(|s| s.text_color(t.ink))
        .active(|s| s.bg(t.card_2))
        .tooltip(move |_, cx| focus_kit::Tooltip::view(tip.clone(), None, cx))
        .child(focus_kit::ellipsis(label))
        .when(active, |this| this.child(active_bar(t)))
        .when(active && focused, |this| this.child(focus_ring(t)))
        .on_click(on_click)
}

pub(crate) fn handle(
    t: &Tokens,
    id: &'static str,
    vertical: bool,
    dragging: bool,
) -> gpui::Stateful<Div> {
    let line = div()
        .when(vertical, |this| this.w(px(1.)).h_full())
        .when(!vertical, |this| this.h(px(1.)).w_full())
        .when(dragging, |this| this.bg(t.ink_3))
        .group_hover(id, |s| s.bg(t.ink_3));
    div()
        .id(id)
        .group(id)
        .absolute()
        .flow_row()
        .items_center()
        .justify_center()
        .when(vertical, |this| {
            this.w(size::HANDLE).top_0().bottom_0().cursor_col_resize()
        })
        .when(!vertical, |this| {
            this.h(size::HANDLE)
                .start_at(px(0.))
                .end_at(px(0.))
                .cursor_row_resize()
        })
        .child(line)
}

/// How far each panel is open, from 0 to 1, while it moves to its place.
#[derive(Default)]
pub struct Moving {
    left: Share,
    right: Share,
    bottom: Share,
}

#[derive(Default)]
struct Share(TransitionState<f32>);

impl Share {
    fn share(&self, open: bool, window: &mut Window, cx: &mut App) -> f32 {
        let target = if open { 1. } else { 0. };
        let policy = focus_kit::fade::slide(cx);
        self.0.sample(target, policy, window, cx).value
    }
}

/// A panel of a given width or height, slid out past its edge of the window by what is not shown
/// of it. It keeps its size as it moves, so only the note is laid out again.
fn moved(panel: AnyElement, size: gpui::Pixels, shown: f32, edge: Edge) -> AnyElement {
    if shown >= 1. {
        return panel;
    }
    let inner = div().absolute().flex().child(panel);
    let frame = div().relative().flex_none().overflow_hidden();
    match edge {
        Edge::Left => frame
            .h_full()
            .w(size * shown)
            .child(inner.h_full().end_at(px(0.))),
        Edge::Right | Edge::Split => frame
            .h_full()
            .w(size * shown)
            .child(inner.h_full().start_at(px(0.))),
        Edge::Bottom => frame
            .w_full()
            .h(size * shown)
            .child(inner.flex_col().w_full().top_0()),
    }
    .into_any_element()
}

impl Shell {
    pub fn render_workspace(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        queries::register(self.library.as_ref());
        let t = *cx.tokens();
        let layout = &self.layout;
        let (left_open, right_open) = (layout.left_open, layout.right_open);
        let (left_w, right_w) = (layout.left_w, layout.right_w);
        let bottom_open = layout.bottom_open;
        let left_shown = self.moving.left.share(left_open, window, cx);
        let right_shown = self.moving.right.share(right_open, window, cx);
        let bottom_shown = self.moving.bottom.share(bottom_open, window, cx);
        let dragging = self.drag.as_ref().map(|d| d.edge);

        let mut center = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .child(self.render_center(window, cx));
        if bottom_shown > 0. {
            let panel = self.render_bottom(window, cx).into_any_element();
            center = center.child(moved(
                panel,
                self.layout.bottom_h,
                bottom_shown,
                Edge::Bottom,
            ));
        }
        if bottom_open {
            let bottom_h = self.layout.bottom_h * bottom_shown;
            center = center.child(
                handle(&t, "handle-bottom", false, dragging == Some(Edge::Bottom))
                    .bottom(bottom_h - size::HANDLE / 2.)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.start_drag(Edge::Bottom, event.position.y, cx);
                        }),
                    ),
            );
        }

        div()
            .relative()
            .flow_row()
            .flex_1()
            .min_h_0()
            .when(left_shown > 0., |this| {
                let panel = self.render_left(left_w, window, cx).into_any_element();
                this.child(moved(panel, left_w, left_shown, Edge::Left))
            })
            .child(center)
            .when(right_shown > 0., |this| {
                let panel = self.render_right(right_w, window, cx).into_any_element();
                this.child(moved(panel, right_w, right_shown, Edge::Right))
            })
            .when(left_open, |this| {
                this.child(
                    handle(&t, "handle-left", true, dragging == Some(Edge::Left))
                        .start_at(left_w * left_shown - size::HANDLE / 2. - px(0.5))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.start_drag(Edge::Left, event.position.x, cx);
                            }),
                        ),
                )
            })
            .when(right_open, |this| {
                this.child(
                    handle(&t, "handle-right", true, dragging == Some(Edge::Right))
                        .end_at(right_w * right_shown - size::HANDLE / 2. - px(0.5))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                                cx.stop_propagation();
                                this.start_drag(Edge::Right, event.position.x, cx);
                            }),
                        ),
                )
            })
    }

    fn render_left(
        &mut self,
        width: gpui::Pixels,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = *cx.tokens();
        let tab = self.layout.left_tab;
        let tabs = [
            (
                LeftTab::Files,
                Icon::FOLDER,
                focus_i18n::t("ui-left-files"),
                "ui-cmd-files",
            ),
            (
                LeftTab::Search,
                Icon::SEARCH,
                focus_i18n::t("ui-left-search"),
                "ui-cmd-search",
            ),
            (LeftTab::Tags, Icon::HASH, focus_i18n::t("ui-left-tags"), ""),
            (
                LeftTab::Bookmarks,
                Icon::BOOKMARK,
                focus_i18n::t("ui-left-bookmarks"),
                "",
            ),
            (
                LeftTab::Calendar,
                Icon::CALENDAR,
                focus_i18n::t("ui-left-calendar"),
                "ui-cmd-calendar",
            ),
        ];
        let content: AnyElement = match tab {
            LeftTab::Files => self.render_files(cx),
            LeftTab::Search => kept(&self.search),
            LeftTab::Tags => match &self.vault_views {
                Some(views) => kept(&views.tags),
                None => empty_state(&t, focus_i18n::t("ui-vault-none")).into_any_element(),
            },
            LeftTab::Bookmarks => self.render_bookmarks(cx),
            LeftTab::Calendar => match &self.vault_views {
                Some(views) => kept(&views.calendar),
                None => empty_state(&t, focus_i18n::t("ui-vault-none")).into_any_element(),
            },
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(width)
            .h_full()
            .border_end_1()
            .border_color(t.line)
            .child(header(&t).px(size::S1).children(tabs.into_iter().map(
                |(which, glyph, label, keys)| {
                    let mut button =
                        IconButton::new(SharedString::from(format!("left-{label}")), glyph, label)
                            .active(which == tab)
                            .tab_stop(false)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.layout.left_tab = which;
                                cx.notify();
                            }));
                    if !keys.is_empty() {
                        button = button.shortcut(crate::actions::shortcut(keys));
                    }
                    div()
                        .relative()
                        .flow_row()
                        .items_center()
                        .h_full()
                        .px(size::S1)
                        .child(button)
                        .when(which == tab, |this| this.child(active_bar(&t)))
                },
            )))
            .child(div().flex_1().min_h_0().child(content))
    }

    fn render_files(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        if let Some(error) = &self.vault_error {
            return div()
                .flex()
                .flex_col()
                .gap(size::S3)
                .p(size::S4)
                .child(div().ui_sm().text_color(t.danger).child(error.clone()))
                .child(
                    Button::new("open-vault", focus_i18n::t("ui-vault-open-folder"))
                        .on_click(cx.listener(|this, _, window, cx| this.prompt_vault(window, cx))),
                )
                .into_any_element();
        }
        if self.library.is_none() {
            if self.vault_root.is_some() {
                return empty_state(&t, focus_i18n::t("ui-vault-loading")).into_any_element();
            }
            return div()
                .flex()
                .flex_col()
                .gap(size::S3)
                .p(size::S4)
                .child(
                    div()
                        .ui_sm()
                        .text_color(t.ink_3)
                        .child(focus_i18n::t("ui-vault-none")),
                )
                .child(
                    Button::new("open-vault", focus_i18n::t("ui-vault-open-folder"))
                        .on_click(cx.listener(|this, _, window, cx| this.prompt_vault(window, cx))),
                )
                .into_any_element();
        }
        match &self.vault_views {
            Some(views) => kept(&views.tree),
            None => empty_state(&t, focus_i18n::t("ui-vault-loading")).into_any_element(),
        }
    }

    fn render_bookmarks(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        match &self.vault_views {
            Some(views) => kept(&views.bookmarks),
            None => empty_state(&t, focus_i18n::t("ui-vault-none")).into_any_element(),
        }
    }

    fn render_right(
        &mut self,
        width: gpui::Pixels,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = *cx.tokens();
        let ops = self.prefs.read(cx).bool("ops.enabled");
        let tab = match self.layout.right_tab {
            RightTab::Ai if !self.prefs.read(cx).bool("ai.enabled") => RightTab::Outline,
            tab => tab,
        };
        let mut tabs = vec![
            (RightTab::Outline, focus_i18n::t("ui-right-outline")),
            (RightTab::Links, focus_i18n::t("ui-right-links")),
            (RightTab::Info, focus_i18n::t("ui-right-info")),
        ];
        if self.prefs.read(cx).bool("ai.enabled") {
            tabs.push((RightTab::Ai, focus_i18n::t("ui-right-ai")));
        }
        if ops {
            tabs.push((RightTab::Ops, focus_i18n::t("ui-right-ops")));
        }
        let whole: Option<AnyElement> = match tab {
            RightTab::Ai => self.ai.as_ref().map(kept),
            RightTab::Ops => self.ops.as_ref().map(|ops| kept(&ops.sidebar)),
            RightTab::Links => Some(self.pieces.links()),
            RightTab::Outline => Some(self.pieces.outline()),
            RightTab::Info => Some(self.pieces.info()),
        };
        let content: AnyElement = match tab {
            RightTab::Outline | RightTab::Links | RightTab::Info => gpui::Empty.into_any_element(),
            RightTab::Ai => div()
                .flex()
                .flex_col()
                .gap(size::S3)
                .child(empty_state(&t, focus_i18n::t("ui-ai-no-key")))
                .child(
                    div().px(size::S4).child(
                        Button::new("ai-settings", focus_i18n::t("ui-ai-open-settings"))
                            .icon(Icon::SETTINGS)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_settings(Section::Ai, window, cx)
                            })),
                    ),
                )
                .into_any_element(),
            RightTab::Ops => empty_state(&t, focus_i18n::t("ui-ops-empty")).into_any_element(),
        };
        let strip_focused = self.right_strip.is_focused(window);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(width)
            .h_full()
            .border_start_1()
            .border_color(t.line)
            .child(
                header(&t)
                    .id("right-tabs")
                    .track_focus(&self.right_strip)
                    .on_key_down(strip_keys(false, cx))
                    .min_w_0()
                    .px(size::S1)
                    .children(tabs.into_iter().map(|(which, label)| {
                        text_tab(
                            &t,
                            SharedString::from(format!("right-{label}")),
                            label,
                            (which == tab, strip_focused),
                            cx.listener(move |this, _, _, cx| {
                                this.layout.right_tab = which;
                                cx.notify();
                            }),
                        )
                    })),
            )
            .child(match whole {
                Some(view) => div().flex_1().min_h_0().child(view).into_any_element(),
                None => div()
                    .flex_1()
                    .min_h_0()
                    .child(self.scrolled_right(content))
                    .into_any_element(),
            })
    }

    fn scrolled_right(&self, content: AnyElement) -> AnyElement {
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .id("right-content")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.right_scroll)
                    .child(content),
            )
            .child(focus_kit::scrollbar(
                "right-scrollbar",
                self.right_scroll.clone(),
            ))
            .into_any_element()
    }

    pub fn render_links(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        let (Some(library), Some(note)) = (self.library.clone(), self.last_note(cx)) else {
            return empty_state(&t, focus_i18n::t("ui-info-no-note")).into_any_element();
        };
        let Some(links) = self.note_links(note, cx) else {
            return div().into_any_element();
        };
        let mut rows = vec![LinkRow::Backlinks(links.backlinks.len())];
        rows.extend((0..links.backlinks.len()).map(LinkRow::Backlink));
        rows.extend(self.unlinked_mention_rows(&library, note, cx));
        rows.push(LinkRow::Outgoing(links.outgoing.len()));
        rows.extend((0..links.outgoing.len()).map(LinkRow::Target));
        let (list, rows) = self.links.list(note, rows);
        let row = cx.processor(move |this, at: usize, _, cx| {
            this.link_row(&library, note, &links, &rows[at], cx)
                .unwrap_or_else(|| div().into_any_element())
        });
        let local = self.local_graph.clone().map(|graph| {
            div()
                .flex_none()
                .h(px(240.))
                .border_b_1()
                .border_color(t.line)
                .child(graph)
                .into_any_element()
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .children(local)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(gpui::list(list.clone(), row).size_full().pb(size::S4))
                    .child(focus_kit::scrollbar("links-scrollbar", list)),
            )
            .into_any_element()
    }

    fn link_row(
        &self,
        library: &Arc<Library>,
        note: NoteId,
        links: &NoteLinks,
        row: &LinkRow,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let t = *cx.tokens();
        let section = |title: &str, count: usize| {
            div()
                .flow_row()
                .w_full()
                .items_center()
                .gap(size::S2)
                .px(size::S4)
                .pt(size::S4)
                .pb(size::S1)
                .ui_xs()
                .text_color(t.ink_3)
                .child(focus_i18n::t(title))
                .child(
                    div()
                        .mono_sm()
                        .child(focus_i18n::format_number(count as i64)),
                )
                .into_any_element()
        };
        Some(match row {
            LinkRow::Backlinks(count) => section("ui-links-backlinks", *count),
            LinkRow::Outgoing(count) => section("ui-links-outgoing", *count),
            LinkRow::Unlinked => self.unlinked_header(note, &t, cx),
            LinkRow::Mention { hit, at, nth } => {
                return self.mention_row(library, note, (*hit, *at, *nth), &t, cx);
            }
            LinkRow::Remark(text) => div()
                .w_full()
                .px(size::S4)
                .py(size::S1)
                .ui_sm()
                .text_color(t.ink_3)
                .child(text.clone())
                .into_any_element(),
            LinkRow::Backlink(i) => {
                let link = links.backlinks.get(*i)?;
                let (source, line) = (link.source, link.line);
                let row = match library.note(source) {
                    Some(meta) => TreeRow::new(("backlink", *i), meta.title.to_string())
                        .icon(Icon::FILE_TEXT)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_note(source, false, window, cx);
                            this.pending_line = Some((source, line));
                        })),
                    None => {
                        let path = library.vault().source_path(source)?;
                        let name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        let absolute = library.vault().absolute(&path);
                        TreeRow::new(("backlink", *i), name)
                            .icon(Icon::FILE)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.open_file(&absolute, cx)),
                            )
                    }
                };
                with_excerpt(row, link.context.clone(), &t)
            }
            LinkRow::Target(i) => {
                let (link, target) = links.outgoing.get(*i)?;
                match target {
                    LinkTarget::Note { id, .. } => {
                        let id = *id;
                        let title = library
                            .note(id)
                            .map_or_else(|| link.target.clone(), |note| note.title.to_string());
                        TreeRow::new(("outgoing", *i), title)
                            .icon(Icon::FILE_TEXT)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_note(id, false, window, cx)
                            }))
                            .into_any_element()
                    }
                    _ => TreeRow::new(("outgoing", *i), link.target.clone())
                        .icon(Icon::UNLINK)
                        .into_any_element(),
                }
            }
        })
    }

    pub fn render_outline(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if let Some(outline) = self.render_file_outline(cx) {
            return outline;
        }
        let t = *cx.tokens();
        let (editor, reading, view) = match (self.active_editor().cloned(), self.active_base_view())
        {
            (Some(editor), _) => {
                let note = editor.read(cx);
                let (reading, view) = (note.reading.clone(), note.view);
                (Some(editor), reading, view)
            }
            (None, Some(page)) => (None, page, ViewMode::Reading),
            (None, None) => {
                return empty_state(&t, focus_i18n::t("ui-info-no-note")).into_any_element();
            }
        };
        let Some(built) = reading.read(cx).built().cloned() else {
            return empty_state(&t, focus_i18n::t("ui-note-loading")).into_any_element();
        };
        if built.headings.is_empty() {
            return empty_state(&t, focus_i18n::t("ui-outline-empty")).into_any_element();
        }
        let current = match (&editor, view) {
            (Some(editor), ViewMode::Source) => {
                let line = editor.read(cx).cursor(cx).line;
                built.headings.iter().rposition(|h| h.line <= line)
            }
            _ => reading
                .read(cx)
                .top_item()
                .and_then(|top| built.headings.iter().rposition(|h| h.item <= top)),
        };
        let top = built.headings.iter().map(|h| h.level).min().unwrap_or(1);
        let rows = built.headings.len();
        let list = gpui::uniform_list("outline", rows, move |range, _, _| {
            range
                .map(|i| {
                    let heading = &built.headings[i];
                    let (line, item) = (heading.line, heading.item);
                    let editor = editor.clone();
                    let reading = reading.clone();
                    TreeRow::new(("heading", i), heading.text.clone())
                        .depth((heading.level - top) as usize)
                        .active(current == Some(i))
                        .on_click(move |_, window, cx| {
                            let Some(editor) = &editor else {
                                reading.update(cx, |reading, cx| {
                                    reading.scroll_to_item(item);
                                    cx.notify();
                                });
                                return;
                            };
                            reading.update(cx, |reading, cx| {
                                reading.scroll_to_line(line);
                                cx.notify();
                            });
                            if view != ViewMode::Reading {
                                editor.update(cx, |editor, cx| editor.go_to_line(line, window, cx));
                            }
                        })
                })
                .collect::<Vec<_>>()
        })
        .size_full()
        .py(size::S1)
        .track_scroll(&self.outline_scroll);
        div()
            .relative()
            .size_full()
            .child(list)
            .child(focus_kit::scrollbar(
                "outline-scrollbar",
                self.outline_scroll.clone(),
            ))
            .into_any_element()
    }

    pub fn render_info(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        let Some(editor) = self.active_editor() else {
            return empty_state(&t, focus_i18n::t("ui-info-no-note")).into_any_element();
        };
        let meta = editor.read(cx).meta.clone();
        let modified = meta
            .modified
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| focus_i18n::format_datetime(d.as_secs() as i64))
            .unwrap_or_default();
        let row = |label: String, value: String, mono: bool| {
            div()
                .flow_row()
                .items_start()
                .gap(size::S3)
                .px(size::S4)
                .py(size::S1)
                .child(
                    div()
                        .w(px(72.))
                        .flex_none()
                        .ui_sm()
                        .text_color(t.ink_3)
                        .child(focus_kit::truncated(
                            ElementId::Name(format!("info-key-{label}").into()),
                            label,
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .ui_sm()
                        .when(mono, |d| d.mono_sm_in_row())
                        .text_color(t.ink_2)
                        .child(value),
                )
        };
        let rows = div()
            .flex()
            .flex_col()
            .py(size::S2)
            .child(row(
                focus_i18n::t("ui-info-path"),
                meta.path.display().to_string(),
                true,
            ))
            .child(row(
                focus_i18n::t("ui-info-words"),
                focus_i18n::format_number(i64::from(meta.words)),
                true,
            ))
            .child(row(
                focus_i18n::t("ui-info-size"),
                focus_i18n::format_bytes(meta.size),
                true,
            ))
            .child(row(focus_i18n::t("ui-info-modified"), modified, true))
            .child(row(
                focus_i18n::t("ui-info-headings"),
                focus_i18n::format_number(meta.headings.len() as i64),
                true,
            ))
            .when(!meta.props.is_empty(), |this| {
                this.child(
                    div()
                        .px(size::S4)
                        .pt(size::S4)
                        .pb(size::S2)
                        .ui_xs()
                        .text_color(t.ink_3)
                        .child(focus_i18n::t("ui-info-properties")),
                )
                .children(
                    meta.props
                        .iter()
                        .map(|(key, value)| row(key.clone(), prop_text(value), false)),
                )
            });
        self.scrolled_right(rows.into_any_element())
    }

    fn render_bottom(&mut self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = *cx.tokens();
        let strip_focused = self.bottom_strip.is_focused(window);
        let tab = self.layout.bottom_tab;
        let tabs = [
            (BottomTab::Journal, focus_i18n::t("ui-bottom-journal")),
            (BottomTab::Tasks, focus_i18n::t("ui-bottom-tasks")),
            (BottomTab::Broken, focus_i18n::t("ui-bottom-broken")),
        ];
        let text = match tab {
            BottomTab::Journal => focus_i18n::t("ui-journal-empty"),
            BottomTab::Tasks => focus_i18n::t("ui-tasks-unavailable"),
            BottomTab::Broken => focus_i18n::t("ui-broken-unavailable"),
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .h(self.layout.bottom_h)
            .border_t_1()
            .border_color(t.line)
            .child(
                header(&t)
                    .id("bottom-tabs")
                    .track_focus(&self.bottom_strip)
                    .on_key_down(strip_keys(true, cx))
                    .px(size::S1)
                    .children(tabs.into_iter().map(|(which, label)| {
                        text_tab(
                            &t,
                            SharedString::from(format!("bottom-{label}")),
                            label,
                            (which == tab, strip_focused),
                            cx.listener(move |this, _, _, cx| {
                                this.layout.bottom_tab = which;
                                cx.notify();
                            }),
                        )
                    }))
                    .child(div().flex_1())
                    .child(
                        IconButton::new(
                            "bottom-close",
                            Icon::CLOSE,
                            focus_i18n::t("ui-panel-close"),
                        )
                        .shortcut(crate::actions::shortcut("ui-cmd-toggle-bottom"))
                        .dense(true)
                        .tab_stop(false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.layout.bottom_open = false;
                            cx.notify();
                        })),
                    ),
            )
            .child(match (tab, &self.ops, &self.vault_views) {
                (BottomTab::Journal, Some(ops), _) => div()
                    .flex_1()
                    .min_h_0()
                    .child(kept(&ops.journal))
                    .into_any_element(),
                (BottomTab::Tasks, _, Some(views)) => div()
                    .flex_1()
                    .min_h_0()
                    .child(kept(&views.tasks))
                    .into_any_element(),
                (BottomTab::Broken, _, Some(views)) => div()
                    .flex_1()
                    .min_h_0()
                    .child(kept(&views.broken))
                    .into_any_element(),
                _ => empty_state(&t, text).into_any_element(),
            })
    }
}
