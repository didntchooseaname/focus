use focus_ai::{ApiKey, Provider};
use focus_i18n::{Arg, t as tr, t_args};
use focus_kit::{Button, ButtonKind, Field, Tokens, Type, icon, size};
use gpui::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Task, Window, div, prelude::FluentBuilder, px,
};
use gpui_component::input::InputState;

use crate::dir::Dir;
use crate::events::AiEvent;
use crate::panel::AiPanel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Provider,
    Access,
    Model,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Probe {
    Idle,
    Testing,
    Failed(String),
}

pub(crate) struct Setup {
    pub step: Step,
    pub provider: Option<Provider>,
    pub key: Entity<InputState>,
    pub address: Entity<InputState>,
    pub probe: Probe,
    pub models: Vec<String>,
    pub model: Option<String>,
    task: Option<Task<()>>,
}

pub(crate) const HOSTED: [Provider; 5] = [
    Provider::DeepSeek,
    Provider::OpenCodeGo,
    Provider::OpenCode,
    Provider::OpenAi,
    Provider::Anthropic,
];

pub(crate) const LOCAL: [Provider; 4] = [
    Provider::Ollama,
    Provider::LmStudio,
    Provider::Vllm,
    Provider::Compatible,
];

pub(crate) fn preferred_model(provider: Provider, models: &[String]) -> Option<String> {
    provider
        .default_model()
        .and_then(|wanted| models.iter().find(|m| m.as_str() == wanted))
        .or_else(|| models.first())
        .cloned()
}

pub(crate) fn needs_key(provider: Provider) -> bool {
    provider.spec().key_required
}

impl AiPanel {
    pub fn start_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder(tr("ai-setup-key-placeholder"))
        });
        let address = cx.new(|cx| InputState::new(window, cx));
        self.setup = Some(Setup {
            step: Step::Provider,
            provider: None,
            key,
            address,
            probe: Probe::Idle,
            models: Vec::new(),
            model: None,
            task: None,
        });
        cx.notify();
    }

    pub fn setup_pick(&mut self, provider: Provider, window: &mut Window, cx: &mut Context<Self>) {
        let Some(setup) = self.setup.as_mut() else {
            return;
        };
        setup.provider = Some(provider);
        setup.step = Step::Access;
        setup.probe = Probe::Idle;
        setup.models.clear();
        setup.model = None;
        let base_url = provider.spec().base_url;
        setup.address.update(cx, |input, cx| {
            focus_kit::field::set_field_value(input, base_url, window, cx)
        });
        let focus = if needs_key(provider) {
            setup.key.clone()
        } else {
            setup.address.clone()
        };
        focus.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    pub fn setup_back(&mut self, cx: &mut Context<Self>) {
        if let Some(setup) = self.setup.as_mut() {
            setup.task = None;
            setup.probe = Probe::Idle;
            setup.step = match setup.step {
                Step::Model => Step::Access,
                _ => Step::Provider,
            };
            cx.notify();
        }
    }

    pub fn setup_test(&mut self, cx: &mut Context<Self>) {
        let Some(setup) = self.setup.as_mut() else {
            return;
        };
        let Some(provider) = setup.provider else {
            return;
        };
        if setup.probe == Probe::Testing {
            return;
        }
        let key = setup.key.read(cx).value().trim().to_string();
        if needs_key(provider) && key.is_empty() {
            setup.probe = Probe::Failed(tr("ai-setup-key-missing"));
            cx.notify();
            return;
        }
        let address = setup.address.read(cx).value().trim().to_string();
        setup.probe = Probe::Testing;
        let listing = cx.background_spawn(async move {
            let mut config = focus_ai::Config::for_provider(provider, ApiKey::new(key));
            if !address.is_empty() {
                config.base_url = address;
            }
            config.timeout_secs = 15;
            focus_ai::Client::new(config)
                .models()
                .map(|models| models.into_iter().map(|m| m.id).collect::<Vec<_>>())
        });
        setup.task = Some(cx.spawn(async move |this, cx| {
            let listed = listing.await;
            let _ = this.update(cx, |this, cx| {
                let Some(setup) = this.setup.as_mut() else {
                    return;
                };
                match listed {
                    Ok(models) if models.is_empty() => {
                        setup.probe = Probe::Failed(tr("ai-setup-no-models"));
                    }
                    Ok(models) => {
                        setup.model = preferred_model(provider, &models);
                        setup.models = models;
                        setup.probe = Probe::Idle;
                        setup.step = Step::Model;
                    }
                    Err(error) => {
                        setup.probe = Probe::Failed(
                            crate::errors::describe(&error, provider.spec().label).message,
                        );
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub fn setup_choose(&mut self, model: String, cx: &mut Context<Self>) {
        if let Some(setup) = self.setup.as_mut() {
            setup.model = Some(model);
            cx.notify();
        }
    }

    pub fn setup_finish(&mut self, cx: &mut Context<Self>) {
        let Some(setup) = self.setup.as_mut() else {
            return;
        };
        let (Some(provider), Some(model)) = (setup.provider, setup.model.clone()) else {
            return;
        };
        let key = setup.key.read(cx).value().trim().to_string();
        let address = setup.address.read(cx).value().trim().to_string();
        let base_url =
            (!address.is_empty() && address != provider.spec().base_url).then_some(address);
        setup.probe = Probe::Testing;
        let stored = cx.background_spawn(async move {
            if key.is_empty() {
                return Ok(());
            }
            focus_ai::keystore::provider_key::store(provider, &ApiKey::new(key))
        });
        setup.task = Some(cx.spawn(async move |this, cx| {
            let stored = stored.await;
            let _ = this.update(cx, |this, cx| {
                match stored {
                    Ok(()) => {
                        this.setup = None;
                        cx.emit(AiEvent::SetupDone {
                            provider,
                            model,
                            base_url,
                        });
                    }
                    Err(error) => {
                        eprintln!("focus: storing the key: {error}");
                        if let Some(setup) = this.setup.as_mut() {
                            setup.probe = Probe::Failed(tr("settings-ai-key-store-failed"));
                        }
                    }
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(crate) fn setup_view(
        &self,
        setup: &Setup,
        t: &Tokens,
        dir: Dir,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = *t;
        let column = div()
            .id("ai-setup")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(size::S3)
            .p(size::S4)
            .child(div().ui_strong().text_color(t.ink).child(t_args(
                "ai-setup-title",
                &[("step", Arg::from(step_number(setup.step)))],
            )));
        let body = match (setup.step, setup.provider) {
            (Step::Provider, _) | (_, None) => self.setup_providers(&t, dir, cx),
            (Step::Access, Some(provider)) => self.setup_access(setup, provider, &t, cx),
            (Step::Model, Some(provider)) => self.setup_models(setup, provider, &t, dir, cx),
        };
        let failure = match &setup.probe {
            Probe::Failed(message) => Some(
                div()
                    .ui_sm()
                    .text_color(t.danger)
                    .child(message.clone())
                    .into_any_element(),
            ),
            _ => None,
        };
        column
            .child(body)
            .children(failure)
            .child(
                dir.row()
                    .gap(size::S2)
                    .when(setup.step != Step::Provider, |this| {
                        this.child(
                            Button::new("ai-setup-back", tr("ai-setup-back"))
                                .kind(ButtonKind::Ghost)
                                .on_click(cx.listener(|this, _, _, cx| this.setup_back(cx))),
                        )
                    })
                    .child(
                        Button::new("ai-setup-settings", tr("ai-setup-settings"))
                            .kind(ButtonKind::Ghost)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(AiEvent::OpenSettings))),
                    ),
            )
            .into_any_element()
    }

    fn setup_providers(&self, t: &Tokens, dir: Dir, cx: &mut Context<Self>) -> AnyElement {
        let group = |title: &str, hint: &str, providers: &[Provider], cx: &mut Context<Self>| {
            let t = *t;
            div()
                .flex()
                .flex_col()
                .gap(size::S1)
                .child(div().ui_sm().text_color(t.ink_2).child(tr(title)))
                .child(div().ui_xs().text_color(t.ink_3).child(tr(hint)))
                .children(providers.iter().map(|&provider| {
                    div()
                        .id(gpui::SharedString::from(format!(
                            "ai-setup-{}",
                            provider.spec().id
                        )))
                        .flex()
                        .items_center()
                        .justify_between()
                        .h(px(30.))
                        .px(size::S2)
                        .rounded(size::RADIUS)
                        .cursor_pointer()
                        .text_color(t.ink)
                        .hover(move |s| s.bg(t.card_2))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.setup_pick(provider, window, cx)
                        }))
                        .child(div().ui_sm().child(provider.spec().label))
                        .child(icon(dir.forward(), size::ICON_DENSE).text_color(t.ink_3))
                }))
        };
        div()
            .flex()
            .flex_col()
            .gap(size::S4)
            .child(
                div()
                    .ui_sm()
                    .text_color(t.ink_3)
                    .child(tr("ai-setup-provider")),
            )
            .child(group(
                "ai-setup-hosted",
                "ai-setup-hosted-hint",
                &HOSTED,
                cx,
            ))
            .child(group("ai-setup-local", "ai-setup-local-hint", &LOCAL, cx))
            .into_any_element()
    }

    fn setup_access(
        &self,
        setup: &Setup,
        provider: Provider,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = provider.spec().label;
        let testing = setup.probe == Probe::Testing;
        let field = |title: String, state: &Entity<InputState>| {
            div()
                .flex()
                .flex_col()
                .gap(size::S1)
                .child(div().ui_xs().text_color(t.ink_2).child(title))
                .child(Field::new(state).disabled(testing))
        };
        div()
            .flex()
            .flex_col()
            .gap(size::S3)
            .when(needs_key(provider), |this| {
                this.child(field(
                    t_args("ai-setup-key", &[("provider", Arg::from(label))]),
                    &setup.key,
                ))
                .child(
                    div()
                        .ui_xs()
                        .text_color(t.ink_3)
                        .child(tr("ai-setup-key-hint")),
                )
            })
            .when(!needs_key(provider), |this| {
                this.child(div().ui_xs().text_color(t.ink_3).child(t_args(
                    "ai-setup-local-start",
                    &[("provider", Arg::from(label))],
                )))
            })
            .child(field(
                t_args("ai-setup-address", &[("provider", Arg::from(label))]),
                &setup.address,
            ))
            .child(
                Button::new(
                    "ai-setup-test",
                    tr(if testing {
                        "ai-setup-testing"
                    } else {
                        "ai-setup-test"
                    }),
                )
                .kind(ButtonKind::Primary)
                .disabled(testing)
                .on_click(cx.listener(|this, _, _, cx| this.setup_test(cx))),
            )
            .into_any_element()
    }

    fn setup_models(
        &self,
        setup: &Setup,
        provider: Provider,
        t: &Tokens,
        dir: Dir,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let t = *t;
        let saving = setup.probe == Probe::Testing;
        let rows = setup.models.iter().enumerate().map(|(n, model)| {
            let chosen = setup.model.as_deref() == Some(model.as_str());
            let picked = model.clone();
            dir.row()
                .id(("ai-setup-model", n))
                .items_center()
                .gap(size::S2)
                .h(px(26.))
                .px(size::S2)
                .rounded(size::RADIUS)
                .cursor_pointer()
                .when(chosen, |this| this.bg(t.card_2))
                .hover(move |s| s.bg(t.card_2))
                .on_click(cx.listener(move |this, _, _, cx| this.setup_choose(picked.clone(), cx)))
                .child(div().w(px(14.)).when(chosen, |this| {
                    this.child(icon(focus_kit::Icon::CHECK, size::ICON_DENSE))
                }))
                .child(div().mono_sm().text_color(t.ink).child(model.clone()))
        });
        div()
            .flex()
            .flex_col()
            .gap(size::S2)
            .child(div().ui_sm().text_color(t.ink_3).child(t_args(
                "ai-setup-models",
                &[("provider", Arg::from(provider.spec().label))],
            )))
            .child(
                div()
                    .id("ai-setup-models")
                    .max_h(px(240.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .children(rows),
            )
            .child(
                Button::new("ai-setup-done", tr("ai-setup-done"))
                    .kind(ButtonKind::Primary)
                    .disabled(saving || setup.model.is_none())
                    .on_click(cx.listener(|this, _, _, cx| this.setup_finish(cx))),
            )
            .into_any_element()
    }
}

fn step_number(step: Step) -> i64 {
    match step {
        Step::Provider => 1,
        Step::Access => 2,
        Step::Model => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_provider_is_offered_once() {
        let mut offered: Vec<Provider> = HOSTED.iter().chain(LOCAL.iter()).copied().collect();
        offered.sort_by_key(|p| p.spec().id);
        let mut all = Provider::ALL.to_vec();
        all.sort_by_key(|p| p.spec().id);
        assert_eq!(offered, all);
        assert!(LOCAL.iter().all(|p| p.self_hosted()));
        assert!(HOSTED.iter().all(|p| !p.self_hosted()));
    }

    #[test]
    fn the_default_model_is_chosen_when_the_server_lists_it() {
        let models = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let listed = models(&["deepseek-pro", focus_ai::MODEL_FLASH]);
        assert_eq!(
            preferred_model(Provider::DeepSeek, &listed).as_deref(),
            Some(focus_ai::MODEL_FLASH)
        );
        assert_eq!(
            preferred_model(Provider::Ollama, &models(&["qwen3:8b", "llama3"])).as_deref(),
            Some("qwen3:8b")
        );
        assert_eq!(preferred_model(Provider::OpenAi, &[]), None);
    }
}
