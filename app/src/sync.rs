use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use focus_kit::Tone;
use focus_kit::{ActiveTokens, dot, size};
use focus_sync::forge::{self, Forge};
use focus_sync::{
    Confirmed, Deletions, Direction, Error, Options, Remote, Report, Resolution, Side, Token,
};
use gpui::{
    AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Task, Window, div,
};

use crate::notices::{NoticeAction, NoticeText};
use crate::settings::schema::{Prefs, Value};
use crate::shell::Shell;

const QUIET_AFTER: Duration = Duration::from_secs(3);
const CLOSING_WITHIN: Duration = Duration::from_secs(10);
const MEGABYTE: f64 = 1024. * 1024.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Manual,
    Enabled,
    Open,
    Timer,
    Change,
}

impl Trigger {
    fn asked(self) -> bool {
        matches!(self, Trigger::Manual | Trigger::Enabled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub sent: usize,
    pub received: usize,
    pub conflicts: Vec<PathBuf>,
    pub too_large: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub at: i64,
    pub result: Result<Summary, String>,
}

enum Click {
    Nothing,
    Now,
    Settings,
    Question,
    Review(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Send,
    Restore,
    Apply,
    Keep,
}

impl Answer {
    pub fn label(self) -> &'static str {
        match self {
            Answer::Send => "sync-answer-send",
            Answer::Restore => "sync-answer-restore",
            Answer::Apply => "sync-answer-apply",
            Answer::Keep => "sync-answer-keep",
        }
    }
}

#[derive(Default)]
pub struct SyncModel {
    pub running: bool,
    pub last: Option<Outcome>,
    pub copies: Vec<PathBuf>,
    pub question: Option<Deletions>,
}

#[derive(Default)]
pub struct Runtime {
    model: Option<Entity<SyncModel>>,
    running: Option<Task<()>>,
    stop: Option<Arc<AtomicBool>>,
    again: bool,
    changed_while_running: bool,
    timer: Option<Task<()>>,
    waiting: Option<Task<()>>,
    quiet_until: Option<Instant>,
    last_error: Option<String>,
    loaded: Option<PathBuf>,
    confirmed: Confirmed,
    asked: Option<String>,
}

#[derive(Clone)]
pub struct Plan {
    pub forge: Forge,
    pub server: String,
    pub repository: String,
    pub url: String,
    pub token_host: Option<String>,
    pub options: Options,
}

pub fn service(prefs: &Prefs) -> Forge {
    Forge::ALL
        .get(prefs.choice("sync.service"))
        .copied()
        .unwrap_or(Forge::GitHub)
}

pub fn token_host(forge: Forge, server: &str) -> Option<String> {
    match forge {
        Forge::GitHub => Some("github.com".to_string()),
        Forge::Forgejo | Forge::Gitea => {
            let address = forge::server_address(server)?;
            let rest = address.split_once("://")?.1;
            Some(rest.split('/').next()?.to_string())
        }
        Forge::Other => None,
    }
}

pub fn plan(prefs: &Prefs) -> Option<Plan> {
    let forge = service(prefs);
    let server = if forge.needs_server() {
        forge::server_address(&prefs.text("sync.server"))?
    } else {
        String::new()
    };
    let repository = prefs.text("sync.repository").trim().to_string();
    let url = forge.clone_url(&server, &repository)?;
    let branch = prefs.text("sync.branch").trim().to_string();
    let device = prefs.text("sync.device").trim().to_string();
    let options = Options {
        branch: if branch.is_empty() {
            "main".into()
        } else {
            branch
        },
        direction: match prefs.choice("sync.direction") {
            1 => Direction::ReceiveOnly,
            2 => Direction::SendOnly,
            _ => Direction::Both,
        },
        resolution: match prefs.choice("sync.conflicts") {
            1 => Resolution::KeepLocal,
            2 => Resolution::KeepRemote,
            _ => Resolution::KeepBoth,
        },
        device: if device.is_empty() {
            focus_sync::device_name()
        } else {
            device
        },
        message: prefs.text("sync.message"),
        identity: None,
        max_file_bytes: (prefs.number("sync.max_file").max(1.) * MEGABYTE) as u64,
        leave_out: prefs
            .text("sync.leave_out")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_string)
            .collect(),
        deletion_limit: Some(prefs.number("sync.confirm_deletions").max(0.) as usize),
        confirmed: Confirmed::default(),
    };
    Some(Plan {
        token_host: token_host(forge, &server),
        forge,
        server,
        repository,
        url,
        options,
    })
}

fn remote_of(plan: &Plan) -> Remote {
    let token = plan
        .token_host
        .as_deref()
        .and_then(focus_ai::keystore::sync_token::load)
        .map(|secret| Token {
            user: plan.forge.git_user(None),
            secret,
        });
    Remote {
        url: plan.url.clone(),
        token,
    }
}

pub fn error_text(error: &Error, plan: &Plan) -> String {
    use focus_i18n::{t, t_args};
    let detail = |text: &str| text.trim().to_string();
    match error {
        Error::GitMissing => t("sync-error-git-missing"),
        Error::InsideRepository(top) => t_args(
            "sync-error-inside",
            &[("path", top.display().to_string().as_str().into())],
        ),
        Error::Unfinished(kind) => t_args("sync-error-unfinished", &[("kind", (*kind).into())]),
        Error::Busy => t("sync-error-busy"),
        Error::Detached => t_args(
            "sync-error-detached",
            &[("branch", plan.options.branch.as_str().into())],
        ),
        Error::OtherBranch { current, wanted } => t_args(
            "sync-error-branch",
            &[
                ("current", current.as_str().into()),
                ("wanted", wanted.as_str().into()),
            ],
        ),
        Error::Auth(_) => t("sync-error-auth"),
        Error::NotFound(_) => t_args(
            "sync-error-not-found",
            &[("repository", plan.repository.as_str().into())],
        ),
        Error::Network(text) => t_args(
            "sync-error-network",
            &[("detail", detail(text).as_str().into())],
        ),
        Error::RemoteAhead => t("sync-error-remote-ahead"),
        Error::PushRefused(text) => t_args(
            "sync-error-push",
            &[("detail", detail(text).as_str().into())],
        ),
        Error::Changed => t("sync-error-changed"),
        Error::Deletions(deletions) => question_text(deletions),
        Error::Stopped => t("sync-error-stopped"),
        Error::Git { step, message } => t_args(
            "sync-error-git",
            &[
                ("step", step.as_str().into()),
                ("detail", detail(message).as_str().into()),
            ],
        ),
        Error::Io { path, source } => t_args(
            "sync-error-io",
            &[
                ("path", path.display().to_string().as_str().into()),
                ("detail", source.to_string().as_str().into()),
            ],
        ),
    }
}

pub fn question_text(deletions: &Deletions) -> String {
    use focus_i18n::t_args;
    const SHOWN: usize = 3;
    let mut names: Vec<String> = deletions
        .paths
        .iter()
        .take(SHOWN)
        .map(|p| p.display().to_string())
        .collect();
    let more = deletions.paths.len().saturating_sub(SHOWN);
    if more > 0 {
        names.push(t_args(
            "sync-question-more",
            &[("count", (more as i64).into())],
        ));
    }
    let names = names.join(", ");
    let count = (deletions.paths.len() as i64).into();
    match (deletions.side, &deletions.device) {
        (Side::Here, _) => t_args(
            "sync-question-here",
            &[("count", count), ("names", names.as_str().into())],
        ),
        (Side::Server, Some(device)) => t_args(
            "sync-question-server",
            &[
                ("count", count),
                ("device", device.as_str().into()),
                ("names", names.as_str().into()),
            ],
        ),
        (Side::Server, None) => t_args(
            "sync-question-server-unknown",
            &[("count", count), ("names", names.as_str().into())],
        ),
    }
}

fn is_note(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
}

fn keep_replaced(root: &Path, report: &Report, history: &focus_history::History) {
    for replaced in report.replaced.iter().filter(|r| is_note(&r.path)) {
        let kept = history.keep(&replaced.path, focus_history::Kind::Sync, || {
            focus_sync::blob(root, &replaced.blob).map_err(std::io::Error::other)
        });
        if let Err(error) = kept {
            eprintln!(
                "focus: keeping the version of {} replaced by the sync: {error}",
                replaced.path.display()
            );
        }
    }
}

fn summary(report: &Report) -> Summary {
    Summary {
        sent: report.sent.len(),
        received: report.received.len(),
        conflicts: report
            .conflicts
            .iter()
            .filter(|c| c.copy.is_some())
            .map(|c| c.path.clone())
            .collect(),
        too_large: report.too_large.len(),
    }
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

impl Shell {
    pub fn sync_prefs_vault(&self) -> Option<PathBuf> {
        self.sync.loaded.clone()
    }

    pub fn sync_model(&mut self, cx: &mut Context<Self>) -> Entity<SyncModel> {
        if let Some(model) = &self.sync.model {
            return model.clone();
        }
        let model = cx.new(|_| SyncModel::default());
        self.sync.model = Some(model.clone());
        model
    }

    fn sync_on(&self, cx: &Context<Self>) -> bool {
        self.library.is_some() && self.prefs.read(cx).bool("sync.enabled")
    }

    pub fn load_sync_prefs(&mut self, root: &Path, cx: &mut Context<Self>) {
        self.stop_sync(cx);
        let values = self.store.vault_values(root);
        let prefs = self.prefs.clone();
        prefs.update(cx, |prefs, cx| {
            for (key, value) in values {
                prefs.set(key, value, cx);
            }
        });
        self.sync.loaded = Some(root.to_path_buf());
        if self.store.has_vault_values(root) {
            return;
        }
        let folder = root.to_path_buf();
        let task = cx.background_spawn(async move {
            focus_sync::inspect(&folder)
                .repository
                .filter(|repository| !repository.inside)
                .and_then(|repository| forge::detect(repository.origin.as_deref()?))
        });
        let root = root.to_path_buf();
        cx.spawn(async move |this, cx| {
            let Some(found) = task.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if this.vault_root.as_deref() != Some(root.as_path())
                    || this.store.has_vault_values(&root)
                {
                    return;
                }
                let forge = found.forge.unwrap_or(Forge::Forgejo);
                let index = Forge::ALL.iter().position(|f| *f == forge).unwrap_or(0);
                this.prefs.update(cx, |prefs, cx| {
                    prefs.set("sync.service", Value::Choice(index), cx);
                    prefs.set("sync.server", Value::Text(found.server.into()), cx);
                    prefs.set("sync.repository", Value::Text(found.repository.into()), cx);
                });
            });
        })
        .detach();
    }

    pub fn sync_pref_changed(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "sync.enabled" => {
                self.arm_sync_timer(cx);
                if self.sync_on(cx) {
                    self.sync_now(Trigger::Enabled, cx);
                } else {
                    self.sync.waiting = None;
                }
            }
            "sync.interval" => self.arm_sync_timer(cx),
            "sync.after_change" => self.sync.waiting = None,
            _ => {}
        }
    }

    fn arm_sync_timer(&mut self, cx: &mut Context<Self>) {
        self.sync.timer = None;
        let minutes = self.prefs.read(cx).number("sync.interval");
        if !self.sync_on(cx) || minutes <= 0. {
            return;
        }
        let every = Duration::from_secs_f64(minutes * 60.);
        self.sync.timer = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(every).await;
                if this
                    .update(cx, |this, cx| this.sync_now(Trigger::Timer, cx))
                    .is_err()
                {
                    break;
                }
            }
        }));
    }

    pub fn sync_vault_opened(&mut self, cx: &mut Context<Self>) {
        self.arm_sync_timer(cx);
        self.refresh_sync_copies(cx);
        if self.sync_on(cx) && self.prefs.read(cx).bool("sync.on_open") {
            self.sync_now(Trigger::Open, cx);
        }
    }

    pub fn sync_vault_event(&mut self, structural: bool, cx: &mut Context<Self>) {
        if !self.sync_on(cx) {
            return;
        }
        if structural {
            self.refresh_sync_copies(cx);
        }
        if self.sync.running.is_some() {
            self.sync.changed_while_running = true;
            return;
        }
        if self
            .sync
            .quiet_until
            .is_some_and(|until| Instant::now() < until)
        {
            return;
        }
        self.wait_for_quiet(cx);
    }

    fn wait_for_quiet(&mut self, cx: &mut Context<Self>) {
        let seconds = self.prefs.read(cx).number("sync.after_change");
        if seconds <= 0. {
            return;
        }
        let delay = Duration::from_secs_f64(seconds);
        self.sync.waiting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(delay).await;
            let _ = this.update(cx, |this, cx| {
                this.sync.waiting = None;
                this.sync_now(Trigger::Change, cx);
            });
        }));
    }

    pub fn stop_sync(&mut self, cx: &mut Context<Self>) {
        if let Some(stop) = self.sync.stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        self.sync.running = None;
        self.sync.timer = None;
        self.sync.waiting = None;
        self.sync.again = false;
        self.sync.changed_while_running = false;
        self.sync.last_error = None;
        self.sync.confirmed = Confirmed::default();
        if let Some(text) = self.sync.asked.take() {
            self.withdraw_notice(text, cx);
        }
        let model = self.sync_model(cx);
        model.update(cx, |model, cx| {
            *model = SyncModel::default();
            cx.notify();
        });
    }

    pub fn sync_now(&mut self, trigger: Trigger, cx: &mut Context<Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        if !trigger.asked() && !self.prefs.read(cx).bool("sync.enabled") {
            return;
        }
        if !trigger.asked()
            && self
                .sync
                .model
                .as_ref()
                .is_some_and(|model| model.read(cx).question.is_some())
        {
            return;
        }
        if self.sync.running.is_some() {
            if trigger.asked() {
                self.sync.again = true;
            }
            return;
        }
        self.sync.waiting = None;
        let root = library.root().to_path_buf();
        let Some(mut plan) = plan(self.prefs.read(cx)) else {
            let message = focus_i18n::t("sync-error-incomplete");
            self.sync_failed(trigger, message, cx);
            return;
        };
        plan.options.confirmed = std::mem::take(&mut self.sync.confirmed);
        let history = library.vault().history();
        let dirty: Vec<_> = self
            .all_tabs()
            .into_iter()
            .filter(|tab| {
                let editor = tab.read(cx);
                editor.dirty
                    && !editor.follower
                    && editor.loose.is_none()
                    && matches!(editor.load, crate::editor::Load::Ready)
            })
            .collect();
        let saves: Vec<_> = dirty
            .into_iter()
            .map(|tab| tab.update(cx, |editor, cx| editor.save(false, cx)))
            .collect();
        let stop = Arc::new(AtomicBool::new(false));
        self.sync.stop = Some(stop.clone());
        self.sync.changed_while_running = false;
        let model = self.sync_model(cx);
        model.update(cx, |model, cx| {
            model.running = true;
            cx.notify();
        });
        self.sync.running = Some(cx.spawn(async move |this, cx| {
            for save in saves {
                save.await;
            }
            let worker = plan.clone();
            let result = cx
                .background_spawn(async move {
                    if trigger == Trigger::Change
                        && focus_sync::pending_changes(&root).is_some_and(|n| n == 0)
                    {
                        return None;
                    }
                    let remote = remote_of(&worker);
                    let result = focus_sync::sync(&root, &remote, &worker.options, &stop);
                    if let (Ok(report), Some(history)) = (&result, &history) {
                        keep_replaced(&root, report, history);
                    }
                    Some(result)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.sync_finished(trigger, &plan, result, cx)
            });
        }));
        cx.notify();
    }

    fn sync_finished(
        &mut self,
        trigger: Trigger,
        plan: &Plan,
        result: Option<focus_sync::Result<Report>>,
        cx: &mut Context<Self>,
    ) {
        self.sync.running = None;
        self.sync.stop = None;
        self.sync.quiet_until = Some(Instant::now() + QUIET_AFTER);
        let model = self.sync_model(cx);
        match result {
            None => model.update(cx, |model, cx| {
                model.running = false;
                cx.notify();
            }),
            Some(Ok(report)) => {
                self.sync.last_error = None;
                self.settle_question(cx);
                if !report.kept.is_empty() {
                    self.notify_user(
                        Tone::Ok,
                        focus_i18n::t_args(
                            "sync-notice-kept",
                            &[("count", (report.kept.len() as i64).into())],
                        ),
                        cx,
                    );
                }
                if report.recovered {
                    self.notify_user(Tone::Ok, focus_i18n::t("sync-notice-recovered"), cx);
                }
                let summary = summary(&report);
                if !summary.conflicts.is_empty() {
                    let text = focus_i18n::t_args(
                        "sync-notice-conflicts",
                        &[("count", (summary.conflicts.len() as i64).into())],
                    );
                    self.notify_with(
                        Tone::Warn,
                        NoticeText::Plain(text.into()),
                        vec![NoticeAction::Review(summary.conflicts[0].clone())],
                        cx,
                    );
                }
                if summary.too_large > 0 {
                    let limit = focus_i18n::format_bytes(plan.options.max_file_bytes);
                    self.notify_user(
                        Tone::Warn,
                        focus_i18n::t_args(
                            "sync-notice-too-large",
                            &[
                                ("count", (summary.too_large as i64).into()),
                                ("limit", limit.as_str().into()),
                            ],
                        ),
                        cx,
                    );
                }
                if report.started_repository && trigger.asked() {
                    self.notify_user(Tone::Ok, focus_i18n::t("sync-notice-started"), cx);
                }
                model.update(cx, |model, cx| {
                    model.running = false;
                    model.last = Some(Outcome {
                        at: now(),
                        result: Ok(summary),
                    });
                    cx.notify();
                });
            }
            Some(Err(Error::Stopped)) => model.update(cx, |model, cx| {
                model.running = false;
                cx.notify();
            }),
            Some(Err(Error::Deletions(deletions))) => {
                model.update(cx, |model, cx| {
                    model.running = false;
                    cx.notify();
                });
                self.ask_deletions(deletions, cx);
            }
            Some(Err(error)) => {
                eprintln!("focus: sync: {error}");
                let retry = matches!(error, Error::Changed | Error::Busy);
                let message = error_text(&error, plan);
                self.sync_failed(trigger, message, cx);
                if retry {
                    self.wait_for_quiet(cx);
                }
            }
        }
        self.refresh_sync_copies(cx);
        if std::mem::take(&mut self.sync.again) {
            self.sync_now(Trigger::Manual, cx);
        } else if std::mem::take(&mut self.sync.changed_while_running) {
            self.wait_for_quiet(cx);
        }
        cx.notify();
    }

    fn ask_deletions(&mut self, deletions: Deletions, cx: &mut Context<Self>) {
        let text = question_text(&deletions);
        if let Some(previous) = self.sync.asked.take() {
            self.withdraw_notice(previous, cx);
        }
        let actions = match deletions.side {
            Side::Here => vec![
                NoticeAction::Sync(Answer::Restore),
                NoticeAction::Sync(Answer::Send),
            ],
            Side::Server => vec![
                NoticeAction::Sync(Answer::Keep),
                NoticeAction::Sync(Answer::Apply),
            ],
        };
        self.notify_until_answered(
            Tone::Warn,
            NoticeText::Plain(text.clone().into()),
            actions,
            cx,
        );
        self.sync.asked = Some(text);
        let model = self.sync_model(cx);
        model.update(cx, |model, cx| {
            model.question = Some(deletions);
            cx.notify();
        });
    }

    fn settle_question(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = self.sync.asked.take() {
            self.withdraw_notice(text, cx);
        }
        let model = self.sync_model(cx);
        if model.read(cx).question.is_some() {
            model.update(cx, |model, cx| {
                model.question = None;
                cx.notify();
            });
        }
    }

    pub fn answer_deletions(&mut self, answer: Answer, cx: &mut Context<Self>) {
        let model = self.sync_model(cx);
        let Some(deletions) = model.read(cx).question.clone() else {
            return;
        };
        self.settle_question(cx);
        let paths = deletions.paths;
        match answer {
            Answer::Send => self.sync.confirmed.send = paths,
            Answer::Apply => self.sync.confirmed.apply = paths,
            Answer::Keep => self.sync.confirmed.keep = paths,
            Answer::Restore => {
                let Some(root) = self.library.as_ref().map(|l| l.root().to_path_buf()) else {
                    return;
                };
                let task = cx.background_spawn(async move { focus_sync::restore(&root, &paths) });
                cx.spawn(async move |this, cx| {
                    let result = task.await;
                    let _ = this.update(cx, |this, cx| match result {
                        Ok(back) => {
                            this.notify_user(
                                Tone::Ok,
                                focus_i18n::t_args(
                                    "sync-notice-restored",
                                    &[("count", (back.len() as i64).into())],
                                ),
                                cx,
                            );
                            this.sync_now(Trigger::Manual, cx);
                        }
                        Err(error) => {
                            eprintln!("focus: restoring deleted files: {error}");
                            this.notify_user(
                                Tone::Danger,
                                focus_i18n::t_args(
                                    "sync-notice-restore-failed",
                                    &[("detail", error.to_string().as_str().into())],
                                ),
                                cx,
                            );
                        }
                    });
                })
                .detach();
                return;
            }
        }
        self.sync_now(Trigger::Manual, cx);
    }

    fn sync_failed(&mut self, trigger: Trigger, message: String, cx: &mut Context<Self>) {
        if trigger.asked() || self.sync.last_error.as_deref() != Some(message.as_str()) {
            self.notify_user(
                Tone::Danger,
                focus_i18n::t_args("sync-notice-failed", &[("detail", message.as_str().into())]),
                cx,
            );
        }
        self.sync.last_error = Some(message.clone());
        let model = self.sync_model(cx);
        model.update(cx, |model, cx| {
            model.running = false;
            model.last = Some(Outcome {
                at: now(),
                result: Err(message),
            });
            cx.notify();
        });
    }

    pub fn refresh_sync_copies(&mut self, cx: &mut Context<Self>) {
        let copies: Vec<PathBuf> = self
            .library
            .as_ref()
            .map(|library| {
                library
                    .vault()
                    .tree()
                    .nodes
                    .iter()
                    .filter(|node| {
                        node.path.file_name().is_some_and(|name| {
                            focus_history::conflict_copy(&name.to_string_lossy()).is_some_and(
                                |copy| copy.origin == focus_history::CopyOrigin::FocusSync,
                            )
                        })
                    })
                    .map(|node| node.path.to_path_buf())
                    .collect()
            })
            .unwrap_or_default();
        let model = self.sync_model(cx);
        if model.read(cx).copies != copies {
            model.update(cx, |model, cx| {
                model.copies = copies;
                cx.notify();
            });
        }
    }

    pub fn review_sync_copy(
        &mut self,
        path: &Path,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let original = path
            .file_name()
            .and_then(|name| focus_history::conflict_copy(&name.to_string_lossy()))
            .map(|copy| path.with_file_name(copy.original))
            .unwrap_or_else(|| path.to_path_buf());
        let Some(note) = library.vault().note_by_path(&original) else {
            self.notify_user(Tone::Warn, focus_i18n::t("sync-notice-not-a-note"), cx);
            return;
        };
        self.open_note(note, false, window, cx);
        self.show_versions(note, window, cx);
    }

    pub fn sync_from_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.is_none() {
            return;
        }
        if plan(self.prefs.read(cx)).is_none() {
            self.open_settings(crate::settings::schema::Section::Sync, window, cx);
            return;
        }
        self.sync_now(Trigger::Manual, cx);
    }

    pub fn render_sync_status(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.library.is_none() || !self.prefs.read(cx).bool("sync.enabled") {
            return None;
        }
        let t = *cx.tokens();
        let model = self.sync_model(cx);
        let model = model.read(cx);
        let (color, label, tip, click) = if let Some(question) = &model.question {
            (
                t.warn,
                focus_i18n::t("sync-status-question"),
                question_text(question),
                Click::Question,
            )
        } else if model.running {
            (
                t.ink_3,
                focus_i18n::t("sync-status-running"),
                focus_i18n::t("sync-status-running"),
                Click::Nothing,
            )
        } else if !model.copies.is_empty() {
            let count = (model.copies.len() as i64).into();
            (
                t.warn,
                focus_i18n::t_args("sync-status-conflicts", &[("count", count)]),
                focus_i18n::t("sync-status-conflicts-tip"),
                Click::Review(model.copies[0].clone()),
            )
        } else {
            match &model.last {
                Some(Outcome {
                    at,
                    result: Err(message),
                }) => (
                    t.danger,
                    focus_i18n::t("sync-status-failed"),
                    focus_i18n::t_args(
                        "sync-status-failed-tip",
                        &[
                            ("time", focus_i18n::format_datetime(*at).as_str().into()),
                            ("detail", message.as_str().into()),
                        ],
                    ),
                    Click::Settings,
                ),
                Some(Outcome {
                    at,
                    result: Ok(summary),
                }) => (
                    t.ok,
                    focus_i18n::t("sync-status-done"),
                    focus_i18n::t_args(
                        "sync-status-done-tip",
                        &[
                            ("time", focus_i18n::format_datetime(*at).as_str().into()),
                            ("sent", (summary.sent as i64).into()),
                            ("received", (summary.received as i64).into()),
                        ],
                    ),
                    Click::Now,
                ),
                None => (
                    t.ink_3,
                    focus_i18n::t("sync-status-idle"),
                    focus_i18n::t("sync-status-idle-tip"),
                    Click::Now,
                ),
            }
        };
        let tip: SharedString = tip.into();
        Some(
            div()
                .id("status-sync")
                .flex()
                .flex_row()
                .flex_none()
                .items_center()
                .gap(size::S2)
                .px(size::S1)
                .rounded(size::RADIUS)
                .text_color(if color == t.ok { t.ink_2 } else { color })
                .cursor_pointer()
                .hover(move |s| s.bg(t.card_2))
                .active(move |s| s.bg(t.card_3))
                .child(dot(color))
                .child(label)
                .tooltip(move |_, cx| focus_kit::tooltip::Tooltip::view(tip.clone(), None, cx))
                .on_click(cx.listener(move |this, _, window, cx| match &click {
                    Click::Nothing => {}
                    Click::Now => this.sync_now(Trigger::Manual, cx),
                    Click::Settings => {
                        this.open_settings(crate::settings::schema::Section::Sync, window, cx)
                    }
                    Click::Review(path) => this.review_sync_copy(path, window, cx),
                    Click::Question => {
                        let question = this.sync_model(cx).read(cx).question.clone();
                        if let Some(question) = question {
                            this.ask_deletions(question, cx);
                        }
                    }
                }))
                .into_any_element(),
        )
    }

    pub fn sync_at_quit(&mut self, cx: &mut Context<Self>) {
        let Some(library) = self.library.clone() else {
            return;
        };
        let prefs = self.prefs.read(cx);
        if !prefs.bool("sync.enabled") || !prefs.bool("sync.on_close") {
            return;
        }
        let Some(plan) = plan(prefs) else {
            return;
        };
        if plan.options.direction == Direction::ReceiveOnly {
            return;
        }
        if let Some(stop) = self.sync.stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        let root = library.root().to_path_buf();
        if focus_sync::pending_changes(&root).is_some_and(|n| n == 0) {
            return;
        }
        let stop = Arc::new(AtomicBool::new(false));
        let timer = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(CLOSING_WITHIN);
            timer.store(true, Ordering::Relaxed);
        });
        let remote = remote_of(&plan);
        if let Err(error) = focus_sync::sync(&root, &remote, &plan.options, &stop) {
            eprintln!("focus: sync at exit: {error}");
        }
    }
}
