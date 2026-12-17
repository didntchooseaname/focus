use std::sync::Arc;
use std::time::{Duration, Instant};

use focus_kit::{ActiveTokens, Flow as _, Type, ellipsis, size};
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, Task, div, px, relative};

use crate::library::{LoadProgress, LoadStage};
use crate::shell::Shell;

const SHOWN_AFTER: Duration = Duration::from_millis(400);
const POLL: Duration = Duration::from_millis(100);

pub struct Loading {
    progress: Arc<LoadProgress>,
    index: Option<Arc<focus_search::SearchIndex>>,
    since: Instant,
    seen: (LoadStage, usize, usize),
    shown: bool,
    _poll: Task<()>,
}

impl Shell {
    pub(crate) fn start_loading(&mut self, cx: &mut Context<Self>) -> Arc<LoadProgress> {
        let progress = Arc::new(LoadProgress::default());
        let watched = progress.clone();
        let poll = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let going = this.update(cx, |this, cx| this.poll_loading(&watched, cx));
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        });
        self.loading = Some(Loading {
            seen: progress.now(),
            progress: progress.clone(),
            index: None,
            since: Instant::now(),
            shown: false,
            _poll: poll,
        });
        progress
    }

    pub(crate) fn finish_loading(&mut self, progress: &Arc<LoadProgress>, cx: &mut Context<Self>) {
        if self
            .loading
            .as_ref()
            .is_some_and(|loading| Arc::ptr_eq(&loading.progress, progress))
        {
            self.loading = None;
            cx.notify();
        }
    }

    pub(crate) fn finish_reading(
        &mut self,
        progress: &Arc<LoadProgress>,
        index: Option<&Arc<focus_search::SearchIndex>>,
        cx: &mut Context<Self>,
    ) {
        match (index, self.loading.as_mut()) {
            (Some(index), Some(loading))
                if !index.is_ready() && Arc::ptr_eq(&loading.progress, progress) =>
            {
                loading.index = Some(index.clone());
            }
            _ => {
                let since = self.loading.as_ref().map(|loading| loading.since);
                self.finish_loading(progress, cx);
                if let Some(index) = index {
                    self.index_ready(index, since, cx);
                }
            }
        }
    }

    fn index_ready(
        &mut self,
        index: &Arc<focus_search::SearchIndex>,
        since: Option<Instant>,
        cx: &mut Context<Self>,
    ) {
        let stats = index.stats();
        crate::profile::mark(&format!(
            "index ready ({} notes, {} indexed, {:.0} ms)",
            stats.notes, stats.reindexed, stats.build_ms
        ));
        if std::mem::take(&mut self.rebuilding) {
            let elapsed = since.map_or(Duration::ZERO, |since| since.elapsed());
            let text = focus_i18n::t_args(
                "ui-toast-indexed",
                &[
                    ("count", stats.notes.into()),
                    (
                        "duration",
                        focus_i18n::format_duration(elapsed).as_str().into(),
                    ),
                ],
            );
            self.notify_user(focus_kit::Tone::Ok, text, cx);
        }
    }

    fn poll_loading(&mut self, watched: &Arc<LoadProgress>, cx: &mut Context<Self>) -> bool {
        let Some(loading) = self
            .loading
            .as_mut()
            .filter(|loading| Arc::ptr_eq(&loading.progress, watched))
        else {
            return false;
        };
        if let Some(index) = loading.index.clone().filter(|index| index.is_ready()) {
            let since = loading.since;
            self.loading = None;
            self.index_ready(&index, Some(since), cx);
            cx.notify();
            return false;
        }
        let shown = loading.since.elapsed() >= SHOWN_AFTER;
        let now = watched.now();
        if shown && (!loading.shown || now != loading.seen) {
            cx.notify();
        }
        loading.shown = shown;
        loading.seen = now;
        true
    }

    pub(crate) fn render_loading(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let loading = self.loading.as_ref().filter(|loading| loading.shown)?;
        let t = *cx.tokens();
        let vault = self
            .vault_root
            .as_ref()
            .and_then(|root| root.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (stage, done, total) = loading.seen;
        let key = match stage {
            LoadStage::Reading => "ui-loading-reading",
            LoadStage::Indexing => "ui-loading-indexing",
        };
        let label = focus_i18n::t_args(key, &[("vault", vault.as_str().into())]);
        let count = (total > 0).then(|| {
            format!(
                "{} / {}",
                focus_i18n::format_number(done as i64),
                focus_i18n::format_number(total as i64)
            )
        });
        let fraction = if total > 0 {
            (done as f32 / total as f32).clamp(0., 1.)
        } else {
            0.
        };
        Some(
            div()
                .absolute()
                .top(size::TITLE_BAR)
                .start_at(px(0.))
                .end_at(px(0.))
                .flow_row()
                .items_center()
                .gap(size::S3)
                .h(size::TAB_BAR)
                .px(size::S4)
                .bg(t.bg)
                .border_b_1()
                .border_color(t.line)
                .child(
                    div()
                        .flex()
                        .min_w_0()
                        .ui()
                        .text_color(t.ink)
                        .child(ellipsis(label)),
                )
                .children(
                    count.map(|count| div().flex_none().mono_sm().text_color(t.ink_3).child(count)),
                )
                .child(
                    div()
                        .absolute()
                        .start_at(px(0.))
                        .end_at(px(0.))
                        .bottom(px(-1.))
                        .h(px(2.))
                        .child(
                            div()
                                .absolute()
                                .start_at(px(0.))
                                .top_0()
                                .bottom_0()
                                .w(relative(fraction))
                                .bg(t.ink),
                        ),
                )
                .into_any_element(),
        )
    }
}
