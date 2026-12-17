use std::path::PathBuf;

use focus_kit::{ActiveTokens, Button, ButtonKind, Flow as _, Type, size};
use gpui::{
    AnyElement, AppContext as _, Context, InteractiveElement, MouseButton, ParentElement, Styled,
    Window, div, px,
};

use crate::shell::{Overlay, Shell};

const SHOWN_LINKS: usize = 5;

pub(crate) fn findings(survey: &focus_core::Survey) -> Vec<String> {
    let mut lines = Vec::new();
    if !survey.links_outside.is_empty() {
        lines.push(focus_i18n::t_args(
            "ui-trust-links",
            &[("count", (survey.links_outside.len() as i64).into())],
        ));
        lines.extend(
            survey
                .links_outside
                .iter()
                .take(SHOWN_LINKS)
                .map(|path| format!("  {}", path.display())),
        );
        if survey.links_outside.len() > SHOWN_LINKS {
            lines.push(format!(
                "  {}",
                focus_i18n::t_args(
                    "ui-trust-more",
                    &[(
                        "count",
                        ((survey.links_outside.len() - SHOWN_LINKS) as i64).into()
                    )],
                )
            ));
        }
    }
    if !survey.plugins.is_empty() {
        lines.push(focus_i18n::t_args(
            "ui-trust-plugins",
            &[
                ("count", (survey.plugins.len() as i64).into()),
                ("names", survey.plugins.join(", ").as_str().into()),
            ],
        ));
    }
    lines
}

impl Shell {
    pub fn survey_vault(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        self.restricted = None;
        self.apply_restriction(cx);
        if self.store.settings.trusts(&root) {
            return;
        }
        let surveyed = root.clone();
        let task = cx.background_spawn(async move { focus_core::survey(&surveyed) });
        cx.spawn(async move |this, cx| {
            let survey = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.vault_root.as_deref() != Some(root.as_path()) || !survey.notable() {
                    return;
                }
                this.restricted = Some(survey);
                this.apply_restriction(cx);
                if matches!(this.overlay, Overlay::None) {
                    this.overlay = Overlay::Trust;
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn apply_restriction(&mut self, cx: &mut Context<Self>) {
        let restricted = self.restricted.is_some();
        if let Some(panel) = &self.ai {
            panel.update(cx, |panel, cx| panel.set_restricted(restricted, cx));
        }
    }

    pub fn show_trust(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.restricted.is_some() {
            self.overlay = Overlay::Trust;
            window.focus(&self.modal.primary, cx);
            cx.notify();
        }
    }

    pub fn trust_vault(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(root) = self.vault_root.clone() else {
            return;
        };
        self.store.settings.trust(&root);
        self.schedule_save(cx);
        self.restricted = None;
        self.apply_restriction(cx);
        self.close_overlay(window, cx);
        self.notify_user(focus_kit::Tone::Ok, focus_i18n::t("ui-trust-done"), cx);
    }

    pub fn render_trust(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let survey = self.restricted.as_ref()?;
        let t = *cx.tokens();
        let lines = findings(survey);
        Some(focus_kit::fade_in(
            "fade-trust",
            div()
                .id("trust-veil")
                .absolute()
                .inset_0()
                .flow_row()
                .items_center()
                .justify_center()
                .bg(t.veil)
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| this.close_overlay(window, cx)),
                )
                .child(
                    focus_kit::floating(&t)
                        .id("trust-dialog")
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .flex()
                        .flex_col()
                        .gap(size::S3)
                        .p(size::S4)
                        .w(px(520.))
                        .child(
                            div()
                                .ui()
                                .text_color(t.ink)
                                .child(focus_i18n::t("ui-trust-title")),
                        )
                        .child(
                            div()
                                .ui_sm()
                                .text_color(t.ink_3)
                                .child(focus_i18n::t("ui-trust-why")),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .mono_sm()
                                .text_color(t.ink)
                                .bg(t.card_2)
                                .p(size::S2)
                                .children(lines.into_iter().map(|line| div().child(line))),
                        )
                        .child(
                            div()
                                .ui_sm()
                                .text_color(t.ink_3)
                                .child(focus_i18n::t("ui-trust-effect")),
                        )
                        .child(
                            div()
                                .flow_row()
                                .justify_end()
                                .gap(size::S2)
                                .child(
                                    Button::new("trust-keep", focus_i18n::t("ui-trust-keep"))
                                        .track_focus(&self.modal.primary)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.close_overlay(window, cx)
                                        })),
                                )
                                .child(
                                    Button::new("trust-vault", focus_i18n::t("ui-trust-confirm"))
                                        .kind(ButtonKind::Primary)
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.trust_vault(window, cx)
                                        })),
                                ),
                        ),
                ),
            cx,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_lists_a_few_links_and_counts_the_rest() {
        let survey = focus_core::Survey {
            links_outside: (0..7)
                .map(|n| PathBuf::from(format!("Daily/l{n}")))
                .collect(),
            plugins: vec!["dataview".into(), "shell-commands".into()],
            cut: false,
        };
        let lines = findings(&survey);
        assert_eq!(lines.len(), 1 + SHOWN_LINKS + 1 + 1, "{lines:?}");
        assert!(lines[1].ends_with("Daily/l0"));
        assert!(lines[SHOWN_LINKS + 1].contains('2'));
        assert!(lines.last().unwrap().contains("dataview, shell-commands"));
        assert!(findings(&focus_core::Survey::default()).is_empty());
    }
}
