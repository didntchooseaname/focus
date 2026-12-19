use focus_kit::field::set_field_value;
use focus_kit::{ActiveTokens, Button, ButtonKind, Icon, Type, size};
use focus_sync::forge::{self, ApiError};
use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Styled, Task, Window, div,
    prelude::FluentBuilder,
};

use super::{SettingsEvent, SettingsView};
use crate::sync::{SyncModel, service, token_host};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenFound {
    Keyring,
    Environment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub api: Option<Result<forge::Check, ApiError>>,
    pub git: Result<Vec<String>, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Connection {
    #[default]
    Idle,
    Checking,
    Creating,
    Done(Checked),
    Created(String),
    Failed(String),
}

#[derive(Default)]
pub struct SyncState {
    pub token: Option<Option<TokenFound>>,
    pub connection: Connection,
    pub inspection: Option<focus_sync::Inspection>,
    tasks: Vec<Task<()>>,
    observed: Option<gpui::Subscription>,
}

const SYNC_ROWS_WITHOUT_VAULT: [&str; 1] = ["sync.vault"];

fn api_text(error: &ApiError) -> String {
    match error {
        ApiError::Unauthorized => focus_i18n::t("settings-sync-connection-refused"),
        ApiError::Forbidden(detail)
        | ApiError::Refused {
            message: detail, ..
        } => focus_i18n::t_args(
            "settings-sync-connection-forbidden",
            &[("detail", detail.as_str().into())],
        ),
        ApiError::Network(detail) => focus_i18n::t_args(
            "settings-sync-connection-network",
            &[("detail", detail.as_str().into())],
        ),
        ApiError::BadServer | ApiError::BadRepository => {
            focus_i18n::t("settings-sync-connection-incomplete")
        }
    }
}

impl SettingsView {
    fn sync_vault(&self) -> Option<std::path::PathBuf> {
        self.facts.vault.as_deref().map(std::path::PathBuf::from)
    }

    fn sync_host(&self, cx: &Context<Self>) -> Option<String> {
        let prefs = self.prefs.read(cx);
        token_host(service(prefs), &prefs.text("sync.server"))
    }

    pub(super) fn applies_to_sync(&self, key: &str, cx: &Context<Self>) -> bool {
        if !key.starts_with("sync.") {
            return true;
        }
        if self.facts.vault.is_none() {
            return SYNC_ROWS_WITHOUT_VAULT.contains(&key);
        }
        let forge = service(self.prefs.read(cx));
        match key {
            "sync.server" => forge.needs_server(),
            "sync.token" | "sync.token_status" => forge.has_api(),
            _ => true,
        }
    }

    pub(super) fn start_sync_page(&mut self, cx: &mut Context<Self>) {
        if let Some(model) = self.facts.sync.clone() {
            self.sync.observed = Some(cx.observe(&model, |_, _, cx| cx.notify()));
        }
        self.refresh_sync_token(cx);
        self.inspect_vault(cx);
    }

    pub(super) fn sync_service_changed(&mut self, cx: &mut Context<Self>) {
        self.sync.connection = Connection::Idle;
        self.refresh_sync_token(cx);
    }

    fn inspect_vault(&mut self, cx: &mut Context<Self>) {
        let Some(root) = self.sync_vault() else {
            return;
        };
        let task = cx.background_spawn(async move { focus_sync::inspect(&root) });
        let handle = cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.inspection = Some(found);
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
    }

    pub(super) fn refresh_sync_token(&mut self, cx: &mut Context<Self>) {
        let Some(host) = self.sync_host(cx) else {
            self.sync.token = Some(None);
            return;
        };
        self.sync.token = None;
        let task = cx.background_spawn(async move {
            if focus_ai::keystore::sync_token::from_environment() {
                Some(TokenFound::Environment)
            } else {
                focus_ai::keystore::sync_token::load(&host).map(|_| TokenFound::Keyring)
            }
        });
        let handle = cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.token = Some(found);
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
    }

    pub(super) fn store_sync_token(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.inputs.get("sync.token").cloned() else {
            return;
        };
        let token = input.read(cx).value().trim().to_string();
        if token.is_empty() {
            return;
        }
        input.update(cx, |input, cx| set_field_value(input, "", window, cx));
        let Some(host) = self.sync_host(cx) else {
            self.sync.connection =
                Connection::Failed(focus_i18n::t("settings-sync-connection-incomplete"));
            cx.notify();
            return;
        };
        let task = cx
            .background_spawn(async move { focus_ai::keystore::sync_token::store(&host, &token) });
        let handle = cx.spawn(async move |this, cx| {
            let stored = task.await;
            let _ = this.update(cx, |this, cx| {
                match stored {
                    Ok(()) => {
                        this.refresh_sync_token(cx);
                        this.check_sync(cx);
                    }
                    Err(error) => {
                        eprintln!("focus: storing the sync token: {error}");
                        this.sync.connection =
                            Connection::Failed(focus_i18n::t("settings-sync-token-store-failed"));
                    }
                }
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
    }

    fn forget_sync_token(&mut self, cx: &mut Context<Self>) {
        let Some(host) = self.sync_host(cx) else {
            return;
        };
        let task =
            cx.background_spawn(async move { focus_ai::keystore::sync_token::delete(&host) });
        let handle = cx.spawn(async move |this, cx| {
            task.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.connection = Connection::Idle;
                this.refresh_sync_token(cx);
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
    }

    fn check_sync(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.sync.connection,
            Connection::Checking | Connection::Creating
        ) {
            return;
        }
        let Some(plan) = crate::sync::plan(self.prefs.read(cx)) else {
            self.sync.connection =
                Connection::Failed(focus_i18n::t("settings-sync-connection-incomplete"));
            cx.notify();
            return;
        };
        self.sync.connection = Connection::Checking;
        let task = cx.background_spawn(async move {
            let token = plan
                .token_host
                .as_deref()
                .and_then(focus_ai::keystore::sync_token::load);
            let api = token
                .as_deref()
                .map(|token| forge::check(plan.forge, &plan.server, &plan.repository, token));
            let remote = focus_sync::Remote {
                url: plan.url.clone(),
                token: token.map(|secret| focus_sync::Token {
                    user: plan.forge.git_user(None),
                    secret,
                }),
            };
            let git =
                focus_sync::probe(&remote).map_err(|error| crate::sync::error_text(&error, &plan));
            Checked { api, git }
        });
        let handle = cx.spawn(async move |this, cx| {
            let checked = task.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.connection = Connection::Done(checked);
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
        cx.notify();
    }

    fn create_sync_repository(&mut self, cx: &mut Context<Self>) {
        let Some(plan) = crate::sync::plan(self.prefs.read(cx)) else {
            return;
        };
        let login = match &self.sync.connection {
            Connection::Done(Checked {
                api: Some(Ok(check)),
                ..
            }) => check.login.clone(),
            _ => None,
        };
        self.sync.connection = Connection::Creating;
        let task = cx.background_spawn(async move {
            let token = plan
                .token_host
                .as_deref()
                .and_then(focus_ai::keystore::sync_token::load)
                .ok_or(ApiError::Unauthorized)?;
            forge::create(
                plan.forge,
                &plan.server,
                &plan.repository,
                &token,
                login.as_deref(),
            )
        });
        let handle = cx.spawn(async move |this, cx| {
            let created = task.await;
            let _ = this.update(cx, |this, cx| {
                this.sync.connection = match created {
                    Ok(info) => Connection::Created(info.full_name),
                    Err(error) => Connection::Failed(api_text(&error)),
                };
                cx.notify();
            });
        });
        self.sync.tasks.push(handle);
        cx.notify();
    }

    fn open_sync_page(&mut self, token: bool, cx: &mut Context<Self>) {
        let prefs = self.prefs.read(cx);
        let forge = service(prefs);
        let server = prefs.text("sync.server");
        let address = if token {
            forge.token_page(&server)
        } else {
            forge.repository_page(&server, &prefs.text("sync.repository"))
        };
        if let Some(address) = address {
            cx.emit(SettingsEvent::OpenAddress(address));
        }
    }

    pub(super) fn sync_action(
        &self,
        key: &'static str,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if key != "sync.now" {
            return None;
        }
        let running = self
            .facts
            .sync
            .as_ref()
            .is_some_and(|model| model.read(cx).running);
        Some(
            Button::new(
                key,
                focus_i18n::t(if running {
                    "settings-sync-running"
                } else {
                    "settings-sync-now-action"
                }),
            )
            .icon(if running {
                Icon::LOADER
            } else {
                Icon::ROTATE_CW
            })
            .disabled(running || crate::sync::plan(self.prefs.read(cx)).is_none())
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SettingsEvent::Action("sync.now"))))
            .into_any_element(),
        )
    }

    pub(super) fn sync_info(&self, key: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = *cx.tokens();
        let text = |text: String, color| {
            div()
                .ui()
                .text_color(color)
                .max_w(gpui::px(420.))
                .child(text)
                .into_any_element()
        };
        let column = || div().flex().flex_col().items_end().gap(size::S2);
        let buttons = || {
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_end()
                .gap(size::S2)
        };
        match key {
            "sync.vault" => Some(self.vault_info(cx)),
            "sync.token_status" => {
                let host = self.sync_host(cx);
                let (message, color) = match (&host, self.sync.token) {
                    (None, _) => (focus_i18n::t("settings-sync-token-no-server"), t.ink_3),
                    (_, None) => (focus_i18n::t("settings-sync-token-looking"), t.ink_3),
                    (_, Some(Some(TokenFound::Environment))) => {
                        (focus_i18n::t("settings-sync-token-environment"), t.ink)
                    }
                    (Some(host), Some(Some(TokenFound::Keyring))) => (
                        focus_i18n::t_args(
                            "settings-sync-token-stored",
                            &[("server", host.as_str().into())],
                        ),
                        t.ink,
                    ),
                    (Some(host), Some(None)) => (
                        focus_i18n::t_args(
                            "settings-sync-token-none",
                            &[("server", host.as_str().into())],
                        ),
                        t.ink_3,
                    ),
                };
                let stored = self.sync.token == Some(Some(TokenFound::Keyring));
                let page = {
                    let prefs = self.prefs.read(cx);
                    service(prefs)
                        .token_page(&prefs.text("sync.server"))
                        .is_some()
                };
                Some(
                    column()
                        .child(text(message, color))
                        .child(
                            buttons()
                                .when(page, |row| {
                                    row.child(
                                        Button::new(
                                            "sync-token-page",
                                            focus_i18n::t("settings-sync-token-create"),
                                        )
                                        .icon(Icon::EXTERNAL)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.open_sync_page(true, cx)
                                            }),
                                        ),
                                    )
                                })
                                .when(stored, |row| {
                                    row.child(
                                        Button::new(
                                            "sync-token-forget",
                                            focus_i18n::t("settings-sync-token-forget"),
                                        )
                                        .kind(ButtonKind::Ghost)
                                        .icon(Icon::TRASH)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.forget_sync_token(cx)
                                            }),
                                        ),
                                    )
                                }),
                        )
                        .into_any_element(),
                )
            }
            "sync.connection" => {
                let (message, color, create, open) = self.connection_text(cx);
                let busy = matches!(
                    self.sync.connection,
                    Connection::Checking | Connection::Creating
                );
                Some(
                    column()
                        .child(text(message, color))
                        .child(
                            buttons()
                                .when(create, |row| {
                                    row.child(
                                        Button::new(
                                            "sync-create",
                                            focus_i18n::t("settings-sync-create"),
                                        )
                                        .kind(ButtonKind::Primary)
                                        .icon(Icon::PLUS)
                                        .disabled(busy)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.create_sync_repository(cx)
                                            }),
                                        ),
                                    )
                                })
                                .when(open, |row| {
                                    row.child(
                                        Button::new(
                                            "sync-open-page",
                                            focus_i18n::t("settings-sync-open-page"),
                                        )
                                        .kind(ButtonKind::Ghost)
                                        .icon(Icon::EXTERNAL)
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.open_sync_page(false, cx)
                                            }),
                                        ),
                                    )
                                })
                                .child(
                                    Button::new(
                                        "sync-check",
                                        focus_i18n::t(if busy {
                                            "settings-sync-checking"
                                        } else {
                                            "settings-sync-check"
                                        }),
                                    )
                                    .icon(Icon::CHECK_CIRCLE)
                                    .disabled(busy)
                                    .on_click(cx.listener(|this, _, _, cx| this.check_sync(cx))),
                                ),
                        )
                        .into_any_element(),
                )
            }
            "sync.status" => Some(self.status_info(cx)),
            _ => None,
        }
    }

    fn connection_text(&self, cx: &mut Context<Self>) -> (String, gpui::Hsla, bool, bool) {
        let t = *cx.tokens();
        let prefs = self.prefs.read(cx);
        let repository = prefs.text("sync.repository").trim().to_string();
        let branch = prefs.text("sync.branch").trim().to_string();
        let with =
            |key: &str| focus_i18n::t_args(key, &[("repository", repository.as_str().into())]);
        match &self.sync.connection {
            Connection::Idle => (
                focus_i18n::t("settings-sync-connection-idle"),
                t.ink_3,
                false,
                false,
            ),
            Connection::Checking => (
                focus_i18n::t("settings-sync-checking"),
                t.ink_3,
                false,
                false,
            ),
            Connection::Creating => (
                focus_i18n::t("settings-sync-creating"),
                t.ink_3,
                false,
                false,
            ),
            Connection::Failed(message) => (message.clone(), t.danger, false, false),
            Connection::Created(name) => (
                focus_i18n::t_args(
                    "settings-sync-connection-created",
                    &[("repository", name.as_str().into())],
                ),
                t.ok,
                false,
                true,
            ),
            Connection::Done(checked) => {
                let mut lines: Vec<String> = Vec::new();
                let mut color = t.ok;
                let mut create = false;
                let mut open = false;
                match &checked.api {
                    Some(Err(error)) => {
                        lines.push(api_text(error));
                        color = t.danger;
                    }
                    Some(Ok(check)) => match &check.repository {
                        None => {
                            lines.push(with("settings-sync-connection-missing"));
                            color = t.warn;
                            create = true;
                        }
                        Some(info) => {
                            open = true;
                            if info.can_push == Some(false) {
                                lines.push(with("settings-sync-connection-read-only"));
                                color = t.danger;
                            } else {
                                lines.push(with(if info.private {
                                    "settings-sync-connection-private"
                                } else {
                                    "settings-sync-connection-public"
                                }));
                                if !info.private {
                                    color = t.warn;
                                }
                            }
                        }
                    },
                    None => {}
                }
                match &checked.git {
                    Ok(branches) => {
                        if !create {
                            lines.push(focus_i18n::t("settings-sync-connection-git"));
                        }
                        if !branches.is_empty() && !branches.contains(&branch) {
                            lines.push(focus_i18n::t_args(
                                "settings-sync-connection-new-branch",
                                &[("branch", branch.as_str().into())],
                            ));
                        }
                    }
                    Err(message) if !create => {
                        lines.push(message.clone());
                        color = t.danger;
                    }
                    Err(_) => {}
                }
                (lines.join(" "), color, create, open)
            }
        }
    }

    fn vault_info(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        let plain = |text: String, color| {
            div()
                .ui()
                .text_color(color)
                .max_w(gpui::px(420.))
                .child(text)
                .into_any_element()
        };
        let Some(vault) = self.facts.vault.clone() else {
            return plain(focus_i18n::t("settings-sync-vault-none"), t.ink_3);
        };
        let Some(found) = &self.sync.inspection else {
            return plain(focus_i18n::t("settings-sync-vault-looking"), t.ink_3);
        };
        if found.git.is_none() {
            return plain(focus_i18n::t("sync-error-git-missing"), t.danger);
        }
        let Some(repository) = &found.repository else {
            return plain(
                focus_i18n::t_args(
                    "settings-sync-vault-plain",
                    &[("path", vault.as_str().into())],
                ),
                t.ink,
            );
        };
        if repository.inside {
            return plain(
                focus_i18n::t_args(
                    "sync-error-inside",
                    &[("path", repository.top.display().to_string().as_str().into())],
                ),
                t.danger,
            );
        }
        let none = focus_i18n::t("ui-none");
        let mut column = div()
            .flex()
            .flex_col()
            .items_end()
            .gap(size::S1)
            .child(plain(
                focus_i18n::t_args(
                    "settings-sync-vault-repository",
                    &[
                        (
                            "branch",
                            repository
                                .branch
                                .clone()
                                .unwrap_or(none.clone())
                                .as_str()
                                .into(),
                        ),
                        (
                            "origin",
                            repository.origin.clone().unwrap_or(none).as_str().into(),
                        ),
                        ("count", (repository.changes as i64).into()),
                    ],
                ),
                t.ink,
            ));
        if let Some(kind) = repository.unfinished {
            column = column.child(plain(
                focus_i18n::t_args("sync-error-unfinished", &[("kind", kind.into())]),
                t.danger,
            ));
        }
        if let (Some(origin), Some(plan)) = (
            repository.origin.as_deref(),
            crate::sync::plan(self.prefs.read(cx)),
        ) && origin != plan.url
        {
            column = column.child(plain(
                focus_i18n::t_args(
                    "settings-sync-vault-new-origin",
                    &[("url", plan.url.as_str().into())],
                ),
                t.warn,
            ));
        }
        column.into_any_element()
    }

    fn status_info(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = *cx.tokens();
        let plain = |text: String, color| {
            div()
                .ui()
                .text_color(color)
                .max_w(gpui::px(420.))
                .child(text)
                .into_any_element()
        };
        let Some(model) = self.facts.sync.as_ref().map(|m| m.read(cx)) else {
            return plain(focus_i18n::t("settings-sync-status-never"), t.ink_3);
        };
        let SyncModel {
            running,
            last,
            copies,
            question,
        } = model;
        let mut column = div().flex().flex_col().items_end().gap(size::S1);
        if let Some(question) = question {
            column = column.child(plain(crate::sync::question_text(question), t.warn));
        }
        column = column.child(if *running {
            plain(focus_i18n::t("settings-sync-running"), t.ink_3)
        } else {
            match last {
                None => plain(focus_i18n::t("settings-sync-status-never"), t.ink_3),
                Some(outcome) => {
                    let time = focus_i18n::format_datetime(outcome.at);
                    match &outcome.result {
                        Ok(summary) => plain(
                            focus_i18n::t_args(
                                "settings-sync-status-done",
                                &[
                                    ("time", time.as_str().into()),
                                    ("sent", (summary.sent as i64).into()),
                                    ("received", (summary.received as i64).into()),
                                ],
                            ),
                            t.ink,
                        ),
                        Err(message) => plain(
                            focus_i18n::t_args(
                                "settings-sync-status-failed",
                                &[
                                    ("time", time.as_str().into()),
                                    ("detail", message.as_str().into()),
                                ],
                            ),
                            t.danger,
                        ),
                    }
                }
            }
        });
        if !copies.is_empty() {
            column = column.child(plain(
                focus_i18n::t_args(
                    "settings-sync-status-copies",
                    &[("count", (copies.len() as i64).into())],
                ),
                t.warn,
            ));
        }
        column.into_any_element()
    }
}
