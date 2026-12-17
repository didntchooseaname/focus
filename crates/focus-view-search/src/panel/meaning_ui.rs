use std::sync::Arc;
use std::time::{Duration, Instant};

use focus_ai::Cancel;
use focus_kit::{Button, ButtonKind, ErrorCard, Tokens, Type, size};
use focus_semantic::{Failure, Hit, SemanticIndex, Status};
use gpui::{
    AnyElement, App, AppContext as _, Context, Div, IntoElement, ParentElement, Styled, Window,
    div, prelude::FluentBuilder, px, relative,
};

use super::{Arg, SearchEvent, SearchPanel, t_args, tr};

const DEBOUNCE: Duration = Duration::from_millis(200);
const POLL: Duration = Duration::from_millis(300);
const LIMIT: usize = 20;

#[derive(Clone, Default)]
pub enum Meaning {
    #[default]
    Off,
    AiOff,
    NotLocal,
    On(Arc<SemanticIndex>),
}

impl Meaning {
    fn same(&self, other: &Meaning) -> bool {
        match (self, other) {
            (Meaning::On(a), Meaning::On(b)) => Arc::ptr_eq(a, b),
            (Meaning::Off, Meaning::Off)
            | (Meaning::AiOff, Meaning::AiOff)
            | (Meaning::NotLocal, Meaning::NotLocal) => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shown {
    Off,
    AiOff,
    NotLocal,
    Describe,
    Waiting,
    Nothing,
    Rows,
}

#[derive(Default)]
pub(super) struct MeaningState {
    pub active: bool,
    pub source: Meaning,
    pub address: String,
    pub status: Option<Status>,
    pub hits: Vec<Hit>,
    pub failure: Option<Failure>,
    pub searching: bool,
    pub has_results: bool,
    pub elapsed_ms: f32,
    pub generation: u64,
    pub seen: u64,
    pub watch: u64,
    pub cancel: Option<Cancel>,
}

impl MeaningState {
    fn index(&self) -> Option<Arc<SemanticIndex>> {
        match &self.source {
            Meaning::On(index) => Some(index.clone()),
            _ => None,
        }
    }

    fn forget_results(&mut self) {
        self.hits.clear();
        self.failure = None;
        self.has_results = false;
    }
}

fn progress_line(text: String, fraction: Option<f32>, t: Tokens) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(size::S1)
        .px(size::S3)
        .py(size::S2)
        .border_b_1()
        .border_color(t.line)
        .child(div().ui_sm().text_color(t.ink_3).child(text))
        .when_some(fraction, |d, fraction| {
            d.child(
                div()
                    .h(px(2.))
                    .w_full()
                    .bg(t.line)
                    .child(div().h_full().w(relative(fraction)).bg(t.ink)),
            )
        })
        .into_any_element()
}

impl SearchPanel {
    pub fn set_meaning(
        &mut self,
        source: Meaning,
        address: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.meaning.address = address;
        if self.meaning.source.same(&source) {
            cx.notify();
            return;
        }
        self.stop_meaning();
        self.meaning.source = source;
        self.meaning.status = None;
        self.meaning.seen = 0;
        self.meaning.forget_results();
        if self.meaning.active {
            self.watch_meaning(window, cx);
            self.run_search(window, cx);
        }
        cx.notify();
    }

    pub fn meaning_active(&self) -> bool {
        self.meaning.active
    }

    pub fn set_meaning_active(
        &mut self,
        active: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.meaning.active == active {
            return;
        }
        if active && self.replace.open {
            self.set_replace_open(false, window, cx);
        }
        self.meaning.active = active;
        self.sort_open = false;
        self.selected = None;
        self.stop_assist();
        self.assist = Default::default();
        self.reasons.clear();
        self.cites.clear();
        self.stop_meaning();
        self.meaning.forget_results();
        let placeholder = self.field_placeholder();
        self.input.update(cx, |input, cx| {
            input.set_placeholder(placeholder, window, cx)
        });
        if active {
            self.watch_meaning(window, cx);
        }
        self.run_search(window, cx);
        self.focus_field(window, cx);
        cx.notify();
    }

    pub(super) fn stop_meaning(&mut self) {
        if let Some(cancel) = self.meaning.cancel.take() {
            cancel.cancel();
        }
        self.meaning.searching = false;
    }

    fn watch_meaning(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.meaning.watch += 1;
        let watch = self.meaning.watch;
        self.poll_meaning(cx);
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let alive = this.update_in(cx, |this, window, cx| {
                    if !this.meaning.active || this.meaning.watch != watch {
                        return false;
                    }
                    if this.poll_meaning(cx) {
                        this.run_meaning(Duration::ZERO, window, cx);
                    }
                    true
                });
                if !alive.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
    }

    fn poll_meaning(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(index) = self.meaning.index() else {
            return false;
        };
        let status = index.status();
        let recovered = matches!(self.meaning.status, Some(Status::Failed(_)))
            && !matches!(status, Status::Failed(_));
        if self.meaning.status.as_ref() != Some(&status) {
            self.meaning.status = Some(status);
            cx.notify();
        }
        let grown = self.meaning.has_results && index.generation() != self.meaning.seen;
        let retry = recovered && self.meaning.failure.is_some();
        !self.meaning.searching && (grown || retry) && !self.query(cx).trim().is_empty()
    }

    pub(super) fn run_meaning(
        &mut self,
        delay: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.stop_meaning();
        self.meaning.generation += 1;
        let generation = self.meaning.generation;
        let text = self.query(cx).trim().to_string();
        let index = self.meaning.index().filter(|_| !text.is_empty());
        let Some(index) = index else {
            self.meaning.forget_results();
            self.rebuild_rows(cx);
            cx.notify();
            return;
        };
        let cancel = Cancel::new();
        self.meaning.cancel = Some(cancel.clone());
        self.meaning.searching = true;
        let limit = self.options.max_files.clamp(1, LIMIT);
        cx.spawn_in(window, async move |this, cx| {
            if !delay.is_zero() {
                cx.background_executor().timer(delay).await;
            }
            let current = this
                .update(cx, |this, _| this.meaning.generation == generation)
                .unwrap_or(false);
            if !current {
                return;
            }
            let seen = index.generation();
            let started = Instant::now();
            let result = cx
                .background_spawn(async move { index.search(&text, limit, &cancel) })
                .await;
            let elapsed = started.elapsed();
            this.update(cx, |this, cx| {
                this.apply_meaning(generation, seen, result, elapsed, cx)
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    pub(super) fn run_meaning_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.run_meaning(DEBOUNCE, window, cx);
    }

    fn apply_meaning(
        &mut self,
        generation: u64,
        seen: u64,
        result: Result<Vec<Hit>, Failure>,
        elapsed: Duration,
        cx: &mut Context<Self>,
    ) {
        if generation != self.meaning.generation {
            return;
        }
        self.meaning.searching = false;
        self.meaning.cancel = None;
        self.meaning.seen = seen;
        self.meaning.elapsed_ms = elapsed.as_secs_f32() * 1000.0;
        match result {
            Ok(hits) => {
                self.meaning.hits = hits;
                self.meaning.failure = None;
                self.meaning.has_results = true;
            }
            Err(failure) => {
                self.meaning.forget_results();
                self.meaning.failure = Some(failure);
            }
        }
        self.rebuild_rows(cx);
        cx.notify();
    }

    fn retry_meaning(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(index) = self.meaning.index() {
            index.retry();
        }
        self.meaning.failure = None;
        self.run_meaning(Duration::ZERO, window, cx);
    }

    pub(super) fn meaning_hits(&self) -> &[Hit] {
        &self.meaning.hits
    }

    pub(super) fn meaning_total(&self) -> (String, Option<Duration>) {
        let m = &self.meaning;
        if m.searching && !m.has_results {
            return (tr("search-searching"), None);
        }
        if !m.has_results {
            return (String::new(), None);
        }
        let text = t_args(
            "search-meaning-count",
            &[("files", Arg::Int(m.hits.len() as i64))],
        );
        let elapsed = (!m.searching).then(|| Duration::from_millis(m.elapsed_ms.round() as u64));
        (text, elapsed)
    }

    fn failure_text(&self, failure: &Failure, model: &str) -> String {
        match failure {
            Failure::Unreachable => t_args(
                "search-meaning-unreachable",
                &[
                    ("address", Arg::Str(&self.meaning.address)),
                    ("model", Arg::Str(model)),
                ],
            ),
            Failure::Refused(detail) => {
                t_args("search-meaning-refused", &[("detail", Arg::Str(detail))])
            }
            Failure::Unreadable(detail) => {
                t_args("search-meaning-unreadable", &[("detail", Arg::Str(detail))])
            }
        }
    }

    fn settings_button(&self, id: &'static str, cx: &mut Context<Self>) -> Button {
        Button::new(id, tr("search-meaning-open-settings"))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(SearchEvent::OpenSettings)))
    }

    pub(super) fn meaning_banner(&self, t: Tokens, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.meaning.active {
            return None;
        }
        let index = self.meaning.index()?;
        let failure = match &self.meaning.status {
            Some(Status::Failed(failure)) => Some(failure.clone()),
            _ => None,
        }
        .or_else(|| self.meaning.failure.clone());
        if let Some(failure) = failure {
            let card = ErrorCard::new(self.failure_text(&failure, index.model()))
                .action(
                    Button::new("meaning-retry", tr("search-meaning-retry"))
                        .kind(ButtonKind::Primary)
                        .on_click(
                            cx.listener(|this, _, window, cx| this.retry_meaning(window, cx)),
                        ),
                )
                .action(self.settings_button("meaning-failed-settings", cx));
            return Some(
                div()
                    .flex_none()
                    .px(size::S3)
                    .py(size::S2)
                    .child(card)
                    .into_any_element(),
            );
        }
        match self.meaning.status {
            Some(Status::Loading) => Some(progress_line(tr("search-meaning-loading"), None, t)),
            Some(Status::Indexing { done, total }) => {
                let fraction = if total == 0 {
                    0.0
                } else {
                    (done as f32 / total as f32).clamp(0.0, 1.0)
                };
                Some(progress_line(
                    t_args(
                        "search-meaning-indexing",
                        &[
                            ("done", Arg::Int(done as i64)),
                            ("total", Arg::Int(total as i64)),
                        ],
                    ),
                    Some(fraction),
                    t,
                ))
            }
            _ => None,
        }
    }

    pub(super) fn meaning_shown(&self, cx: &App) -> Option<Shown> {
        if !self.meaning.active {
            return None;
        }
        let m = &self.meaning;
        Some(match &m.source {
            Meaning::Off => Shown::Off,
            Meaning::AiOff => Shown::AiOff,
            Meaning::NotLocal => Shown::NotLocal,
            Meaning::On(_) if self.query(cx).trim().is_empty() => Shown::Describe,
            Meaning::On(_) if !self.rows.is_empty() => Shown::Rows,
            Meaning::On(_) if m.has_results && !m.searching => Shown::Nothing,
            Meaning::On(_) => Shown::Waiting,
        })
    }

    pub(super) fn meaning_body(&self, t: Tokens, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (title, hint, settings) = match self.meaning_shown(cx)? {
            Shown::Off => (
                tr("search-meaning-off-title"),
                tr("search-meaning-off-hint"),
                true,
            ),
            Shown::AiOff => (
                tr("search-meaning-off-title"),
                tr("search-meaning-ai-off-hint"),
                true,
            ),
            Shown::NotLocal => (
                tr("search-meaning-not-local-title"),
                t_args(
                    "search-meaning-not-local-hint",
                    &[("address", Arg::Str(&self.meaning.address))],
                ),
                true,
            ),
            Shown::Describe => (
                tr("search-meaning-empty-title"),
                tr("search-meaning-empty-hint"),
                false,
            ),
            Shown::Nothing => (
                tr("search-no-results"),
                tr("search-meaning-none-hint"),
                false,
            ),
            Shown::Waiting => return Some(div().into_any_element()),
            Shown::Rows => return None,
        };
        let extra: Option<Div> = settings.then(|| {
            div()
                .flex()
                .pt(size::S2)
                .child(self.settings_button("meaning-open-settings", cx))
        });
        Some(
            self.placeholder(t, title, Some(hint), extra)
                .into_any_element(),
        )
    }
}
