use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::time::{Duration, Instant};

use focus_kit::{Button, ButtonKind, Toast, Tone, size};
use gpui::{
    ClipboardItem, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div,
};

use crate::shell::Shell;

const VISIBLE: usize = 3;

#[derive(Clone, PartialEq)]
pub enum NoticeText {
    Plain(SharedString),
    Vault(focus_view_vault::Message),
}

impl NoticeText {
    fn text(&self, root: Option<&Path>) -> SharedString {
        let text = match self {
            NoticeText::Plain(text) => text.to_string(),
            NoticeText::Vault(message) => message.text(),
        };
        shorten_paths(&text, root, focus_core::settings::home_dir().as_deref()).into()
    }
}

pub(crate) fn shorten_paths(text: &str, root: Option<&Path>, home: Option<&Path>) -> String {
    let prefix = |dir: &Path| format!("{}{MAIN_SEPARATOR}", dir.display());
    let mut text = text.to_string();
    if let Some(root) = root.filter(|r| r.parent().is_some()) {
        text = text.replace(&prefix(root), "");
    }
    if let Some(home) = home.filter(|h| h.parent().is_some()) {
        text = text.replace(&prefix(home), &format!("~{MAIN_SEPARATOR}"));
    }
    text
}

#[derive(Clone, PartialEq)]
pub enum NoticeAction {
    OpenFile(PathBuf),
    CopyPath(String),
    Review(PathBuf),
    Sync(crate::sync::Answer),
}

impl NoticeAction {
    fn label(&self) -> String {
        focus_i18n::t(match self {
            NoticeAction::OpenFile(_) => "ui-notice-open",
            NoticeAction::CopyPath(_) => "ui-notice-copy-path",
            NoticeAction::Review(_) => "sync-notice-review",
            NoticeAction::Sync(answer) => answer.label(),
        })
    }
}

impl<T: Into<SharedString>> From<T> for NoticeText {
    fn from(text: T) -> NoticeText {
        NoticeText::Plain(text.into())
    }
}

struct Notice {
    id: u64,
    tone: Tone,
    text: NoticeText,
    actions: Vec<NoticeAction>,
    left: Option<Duration>,
    countdown: Option<(Instant, gpui::Task<()>)>,
}

#[derive(Default)]
pub struct Notices {
    shown: Vec<Notice>,
    next: u64,
}

impl Shell {
    pub fn notify_user(
        &mut self,
        tone: Tone,
        text: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        self.notify(tone, NoticeText::Plain(text.into()), cx);
    }

    pub fn notify(&mut self, tone: Tone, text: NoticeText, cx: &mut Context<Self>) {
        self.notify_with(tone, text, Vec::new(), cx);
    }

    pub fn notify_with(
        &mut self,
        tone: Tone,
        text: NoticeText,
        actions: Vec<NoticeAction>,
        cx: &mut Context<Self>,
    ) {
        self.show_notice(tone, text, actions, false, cx);
    }

    pub fn notify_until_answered(
        &mut self,
        tone: Tone,
        text: NoticeText,
        actions: Vec<NoticeAction>,
        cx: &mut Context<Self>,
    ) {
        self.show_notice(tone, text, actions, true, cx);
    }

    fn show_notice(
        &mut self,
        tone: Tone,
        text: NoticeText,
        actions: Vec<NoticeAction>,
        lasting: bool,
        cx: &mut Context<Self>,
    ) {
        let notices = &mut self.notices;
        notices
            .shown
            .retain(|notice| !(notice.tone == tone && notice.text == text));
        let id = notices.next;
        notices.next += 1;
        let left = (tone != Tone::Danger && !lasting).then_some(focus_kit::motion::TOAST);
        notices.shown.push(Notice {
            id,
            tone,
            text,
            actions,
            left,
            countdown: None,
        });
        if notices.shown.len() > VISIBLE {
            notices.shown.remove(0);
        }
        self.run_countdown(id, cx);
        cx.notify();
    }

    pub fn notify_crash(&mut self, log: PathBuf, cx: &mut Context<Self>) {
        let path = log.display().to_string();
        self.notify_with(
            Tone::Danger,
            NoticeText::Plain(
                focus_i18n::t_args("ui-crash-notice", &[("path", path.as_str().into())]).into(),
            ),
            vec![NoticeAction::OpenFile(log), NoticeAction::CopyPath(path)],
            cx,
        );
    }

    pub fn withdraw_notice(&mut self, text: impl Into<SharedString>, cx: &mut Context<Self>) {
        let text = NoticeText::Plain(text.into());
        self.notices.shown.retain(|notice| notice.text != text);
        cx.notify();
    }

    fn run_countdown(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(notice) = self.notices.shown.iter_mut().find(|notice| notice.id == id) else {
            return;
        };
        let Some(left) = notice.left else { return };
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(left).await;
            let _ = this.update(cx, |this, cx| this.close_notice(id, cx));
        });
        notice.countdown = Some((Instant::now(), task));
    }

    fn hover_notice(&mut self, id: u64, hovered: bool, cx: &mut Context<Self>) {
        let Some(notice) = self.notices.shown.iter_mut().find(|notice| notice.id == id) else {
            return;
        };
        if hovered {
            if let (Some((started, _)), Some(left)) = (notice.countdown.take(), notice.left) {
                notice.left = Some(left.saturating_sub(started.elapsed()));
            }
        } else if notice.countdown.is_none() {
            self.run_countdown(id, cx);
        }
    }

    pub fn hover_newest_notice(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(id) = self.notices.shown.last().map(|notice| notice.id) else {
            return false;
        };
        self.hover_notice(id, true, cx);
        true
    }

    fn close_notice(&mut self, id: u64, cx: &mut Context<Self>) {
        self.notices.shown.retain(|notice| notice.id != id);
        cx.notify();
    }

    fn run_notice_action(
        &mut self,
        action: NoticeAction,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            NoticeAction::Review(path) => self.review_sync_copy(&path, window, cx),
            NoticeAction::Sync(answer) => self.answer_deletions(answer, cx),
            NoticeAction::OpenFile(path) => self.open_document(&path, cx),
            NoticeAction::CopyPath(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.notify_user(Tone::Ok, focus_i18n::t("vault-copied-path"), cx);
            }
        }
    }

    pub fn render_notices(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if self.notices.shown.is_empty() {
            return None;
        }
        let dir = focus_kit::Dir::current();
        let label = focus_i18n::t("ui-toast-close");
        let root = self.vault_root.clone();
        let stack = self.notices.shown.iter().map(|notice| {
            let id = notice.id;
            let text = notice.text.text(root.as_deref());
            let full = text.clone();
            let toast = notice.actions.iter().enumerate().fold(
                Toast::new(notice.tone, text),
                |toast, (n, action)| {
                    let action = action.clone();
                    toast.action(
                        Button::new(("notice-action", id as usize * 4 + n), action.label())
                            .kind(ButtonKind::Ghost)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.run_notice_action(action.clone(), window, cx)
                            })),
                    )
                },
            );
            div()
                .id(("notice", id as usize))
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    this.hover_notice(id, *hovered, cx)
                }))
                .tooltip(move |_, cx| focus_kit::Tooltip::view(full.clone(), None, cx))
                .child(toast.on_close(
                    ("notice-close", id as usize),
                    label.clone(),
                    cx.listener(move |this, _, _, cx| this.close_notice(id, cx)),
                ))
        });
        let column = div()
            .absolute()
            .bottom(size::STATUS_BAR + size::S2)
            .flex()
            .flex_col()
            .gap(size::S2);
        let column = if dir.rtl {
            column.items_start()
        } else {
            column.items_end()
        };
        Some(dir.end(column, size::S3).children(stack).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_in_a_notice_are_shown_from_the_vault_or_the_home_folder() {
        let root = Path::new("/home/ana/Notes");
        let home = Path::new("/home/ana");
        assert_eq!(
            shorten_paths(
                "/home/ana/Notes/dirlink/2026-12-17.md is outside the vault.",
                Some(root),
                Some(home)
            ),
            "dirlink/2026-12-17.md is outside the vault."
        );
        assert_eq!(
            shorten_paths(
                "The report is in /home/ana/.local/share/focus/crash.log.",
                Some(root),
                Some(home)
            ),
            "The report is in ~/.local/share/focus/crash.log."
        );
        assert_eq!(
            shorten_paths(
                "/home/anabel/x.md and /home/ana/NotesOld/y.md",
                Some(root),
                Some(home)
            ),
            "/home/anabel/x.md and ~/NotesOld/y.md"
        );
        assert_eq!(
            shorten_paths("/etc/passwd", Some(Path::new("/")), Some(Path::new("/"))),
            "/etc/passwd"
        );
    }
}
