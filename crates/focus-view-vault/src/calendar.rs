use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use focus_core::{NoteId, Vault, VaultEvent};
use focus_i18n::{Arg, t as tr, t_args};
use focus_kit::{ActiveTokens, Dir, Flow as _, Icon, IconButton, Tokens, Type, size};
use gpui::{
    AnyElement, App, AppContext, Context, EventEmitter, FocusHandle, Focusable, FontWeight,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Task, Window, actions, div, prelude::FluentBuilder, px,
};

use crate::VaultViewEvent;
use crate::notes::{Date, Time, daily_path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Sunday,
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
}

impl Weekday {
    pub const ALL: [Weekday; 7] = [
        Weekday::Sunday,
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn of_language(code: &str) -> Weekday {
        match code.split(['-', '_']).next() {
            Some("en") => Weekday::Sunday,
            Some("ar") => Weekday::Saturday,
            _ => Weekday::Monday,
        }
    }
}

pub fn leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

impl Date {
    pub fn days(self) -> i64 {
        let year = i64::from(self.year) - i64::from(self.month <= 2);
        let era = year.div_euclid(400);
        let year_of_era = year - era * 400;
        let shifted = (i64::from(self.month) + 9) % 12;
        let day_of_year = (153 * shifted + 2) / 5 + i64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era - 719_468
    }

    pub fn from_days(days: i64) -> Date {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted = (5 * day_of_year + 2) / 153;
        let day = (day_of_year - (153 * shifted + 2) / 5 + 1) as u32;
        let month = if shifted < 10 {
            shifted + 3
        } else {
            shifted - 9
        } as u32;
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        Date {
            year: year as i32,
            month,
            day,
        }
    }

    pub fn plus(self, days: i64) -> Date {
        Date::from_days(self.days() + days)
    }

    pub fn weekday(self) -> Weekday {
        Weekday::ALL[(self.days() + 4).rem_euclid(7) as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Month {
    pub year: i32,
    pub month: u32,
}

impl Month {
    pub fn of(date: Date) -> Month {
        Month {
            year: date.year,
            month: date.month,
        }
    }

    pub fn first(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    pub fn day_count(self) -> u32 {
        match self.month {
            2 if leap_year(self.year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    pub fn contains(self, date: Date) -> bool {
        Month::of(date) == self
    }

    pub fn plus(self, months: i32) -> Month {
        let index = self.year * 12 + self.month as i32 - 1 + months;
        Month {
            year: index.div_euclid(12),
            month: index.rem_euclid(12) as u32 + 1,
        }
    }

    pub fn day(self, day: u32) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: day.clamp(1, self.day_count()),
        }
    }

    pub fn weeks(self, start: Weekday) -> Vec<[Date; 7]> {
        let first = self.first();
        let lead = (first.weekday().index() as i64 - start.index() as i64).rem_euclid(7);
        let begin = first.plus(-lead);
        let count = (lead + i64::from(self.day_count()) + 6) / 7;
        (0..count)
            .map(|week| std::array::from_fn(|day| begin.plus(week * 7 + day as i64)))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayNote {
    pub note: NoteId,
    pub open_tasks: usize,
}

const MIDNIGHT: Time = Time { hour: 0, minute: 0 };

pub fn daily_notes(
    vault: &Vault,
    folder: &str,
    format: &str,
    days: impl IntoIterator<Item = Date>,
) -> HashMap<Date, DayNote> {
    days.into_iter()
        .filter_map(|date| {
            let (path, _) = daily_path(folder, format, date, MIDNIGHT);
            let note = vault.note_by_path(&path)?;
            let open_tasks = vault.tasks_of(note).iter().filter(|t| !t.done).count();
            Some((date, DayNote { note, open_tasks }))
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CalendarSettings {
    pub folder: String,
    pub format: String,
    pub week_start: Option<Weekday>,
}

pub(crate) const CONTEXT: &str = "FocusCalendar";

actions!(
    focus_calendar,
    [
        ToLeft,
        ToRight,
        WeekBefore,
        WeekAfter,
        MonthBefore,
        MonthAfter,
        YearBefore,
        YearAfter,
        WeekFirst,
        WeekLast,
        OpenDay,
        OpenDayInTab,
    ]
);

pub(crate) fn bind(cx: &mut App) {
    let c = Some(CONTEXT);
    cx.bind_keys([
        KeyBinding::new("left", ToLeft, c),
        KeyBinding::new("right", ToRight, c),
        KeyBinding::new("up", WeekBefore, c),
        KeyBinding::new("down", WeekAfter, c),
        KeyBinding::new("pageup", MonthBefore, c),
        KeyBinding::new("pagedown", MonthAfter, c),
        KeyBinding::new("shift-pageup", YearBefore, c),
        KeyBinding::new("shift-pagedown", YearAfter, c),
        KeyBinding::new("home", WeekFirst, c),
        KeyBinding::new("end", WeekLast, c),
        KeyBinding::new("enter", OpenDay, c),
        KeyBinding::new("ctrl-enter", OpenDayInTab, c),
    ]);
}

pub type Clock = Rc<dyn Fn() -> Date>;

pub struct Calendar {
    vault: Arc<Vault>,
    settings: CalendarSettings,
    clock: Clock,
    month: Month,
    cursor: Date,
    notes: HashMap<Date, DayNote>,
    loading: Option<(Task<()>, bool)>,
    focus: FocusHandle,
    _midnight: Task<()>,
}

impl EventEmitter<VaultViewEvent> for Calendar {}

impl Focusable for Calendar {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

const CELL: f32 = 34.;
const DAY: f32 = 28.;
const TASK_DOT: f32 = 4.;
const DAY_CHECK: std::time::Duration = std::time::Duration::from_secs(600);

impl Calendar {
    pub fn new(
        vault: Arc<Vault>,
        settings: CalendarSettings,
        clock: Clock,
        cx: &mut Context<Self>,
    ) -> Self {
        let today = clock();
        let mut calendar = Calendar {
            vault,
            settings,
            clock,
            month: Month::of(today),
            cursor: today,
            notes: HashMap::new(),
            loading: None,
            focus: cx.focus_handle(),
            _midnight: Self::follow_midnight(today, cx),
        };
        calendar.load(cx);
        calendar
    }

    fn follow_midnight(mut shown: Date, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(DAY_CHECK).await;
                let followed = this.update(cx, |this, cx| {
                    let today = (this.clock)();
                    if today != shown {
                        shown = today;
                        cx.notify();
                    }
                });
                if followed.is_err() {
                    return;
                }
            }
        })
    }

    pub fn month(&self) -> Month {
        self.month
    }

    pub fn cursor(&self) -> Date {
        self.cursor
    }

    pub fn notes(&self) -> &HashMap<Date, DayNote> {
        &self.notes
    }

    pub fn week_start(&self) -> Weekday {
        self.settings
            .week_start
            .unwrap_or_else(|| Weekday::of_language(&focus_i18n::language()))
    }

    pub fn set_settings(&mut self, settings: CalendarSettings, cx: &mut Context<Self>) {
        if settings != self.settings {
            self.settings = settings;
            self.load(cx);
            cx.notify();
        }
    }

    fn shown_days(&self) -> Vec<Date> {
        let first = self.month.first();
        (-7..42).map(|offset| first.plus(offset)).collect()
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        if let Some((_, stale)) = &mut self.loading {
            *stale = true;
            return;
        }
        let vault = self.vault.clone();
        let (folder, format) = (self.settings.folder.clone(), self.settings.format.clone());
        let days = self.shown_days();
        let task = cx.background_spawn(async move { daily_notes(&vault, &folder, &format, days) });
        let task = cx.spawn(async move |this, cx| {
            let notes = task.await;
            let _ = this.update(cx, |this, cx| {
                let stale = this.loading.take().is_some_and(|(_, stale)| stale);
                this.notes = notes;
                if stale {
                    this.load(cx);
                }
                cx.notify();
            });
        });
        self.loading = Some((task, false));
    }

    fn in_folder(&self, path: &Path) -> bool {
        path.parent() == Some(Path::new(self.settings.folder.trim_matches('/')))
    }

    fn shown(&self, note: NoteId) -> bool {
        self.notes.values().any(|day| day.note == note)
    }

    pub fn vault_changed(&mut self, event: &VaultEvent, cx: &mut Context<Self>) {
        let touched = match event {
            VaultEvent::NoteAdded(id) | VaultEvent::NoteChanged(id) => {
                self.shown(*id)
                    || self
                        .vault
                        .note(*id)
                        .is_some_and(|meta| self.in_folder(&meta.path))
            }
            VaultEvent::NoteRemoved { id, path } => self.shown(*id) || self.in_folder(path),
            VaultEvent::NoteMoved { id, from, to } => {
                self.shown(*id) || self.in_folder(from) || self.in_folder(to)
            }
            VaultEvent::TreeChanged => false,
        };
        if touched {
            self.load(cx);
        }
    }

    pub fn show_month(&mut self, month: Month, cx: &mut Context<Self>) {
        self.cursor = month.day(self.cursor.day);
        self.set_month(month, cx);
    }

    fn set_month(&mut self, month: Month, cx: &mut Context<Self>) {
        if month != self.month {
            self.month = month;
            self.load(cx);
        }
        cx.notify();
    }

    pub fn show_today(&mut self, cx: &mut Context<Self>) {
        let today = (self.clock)();
        self.select(today, cx);
    }

    pub fn select(&mut self, date: Date, cx: &mut Context<Self>) {
        self.cursor = date;
        self.set_month(Month::of(date), cx);
    }

    pub fn move_by(&mut self, days: i64, cx: &mut Context<Self>) {
        self.select(self.cursor.plus(days), cx);
    }

    fn move_visual(&mut self, left: bool, cx: &mut Context<Self>) {
        let forward = left == Dir::current().rtl;
        self.move_by(if forward { 1 } else { -1 }, cx);
    }

    fn move_months(&mut self, months: i32, cx: &mut Context<Self>) {
        let month = Month::of(self.cursor).plus(months);
        self.select(month.day(self.cursor.day), cx);
    }

    fn week_edge(&mut self, last: bool, cx: &mut Context<Self>) {
        let start = self.week_start().index() as i64;
        let into = (self.cursor.weekday().index() as i64 - start).rem_euclid(7);
        let by = if last { 6 - into } else { -into };
        self.move_by(by, cx);
    }

    pub fn open(&mut self, date: Date, new_tab: bool, cx: &mut Context<Self>) {
        self.select(date, cx);
        cx.emit(VaultViewEvent::OpenDaily { date, new_tab });
    }

    fn header(&self, t: &Tokens, cx: &mut Context<Self>) -> impl IntoElement {
        let dir = Dir::current();
        let back = if dir.rtl {
            Icon::CHEVRON_RIGHT
        } else {
            Icon::CHEVRON_LEFT
        };
        let title = t_args(
            "vault-calendar-title",
            &[
                (
                    "month",
                    Arg::Str(&tr(&format!("vault-calendar-month-{}", self.month.month))),
                ),
                ("year", Arg::Str(&self.month.year.to_string())),
            ],
        );
        div()
            .flow_row()
            .flex_none()
            .items_center()
            .gap(size::S1)
            .h(size::SIDEBAR_HEADER)
            .px(size::S2)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_start()
                    .ui_strong()
                    .text_color(t.ink)
                    .child(focus_kit::ellipsis(title)),
            )
            .child(
                IconButton::new("calendar-previous", back, tr("vault-calendar-previous"))
                    .shortcut(focus_i18n::keys_text("pageup"))
                    .tab_stop(false)
                    .on_click(cx.listener(|this, _, _, cx| this.move_months(-1, cx))),
            )
            .child(
                IconButton::new("calendar-today", Icon::CALENDAR, tr("vault-calendar-today"))
                    .tab_stop(false)
                    .on_click(cx.listener(|this, _, _, cx| this.show_today(cx))),
            )
            .child(
                IconButton::new("calendar-next", dir.forward(), tr("vault-calendar-next"))
                    .shortcut(focus_i18n::keys_text("pagedown"))
                    .tab_stop(false)
                    .on_click(cx.listener(|this, _, _, cx| this.move_months(1, cx))),
            )
    }

    fn weekday_row(&self, t: &Tokens) -> impl IntoElement {
        let start = self.week_start().index();
        div()
            .flow_row()
            .flex_none()
            .px(size::S2)
            .children((0..7).map(|offset| {
                let day = (start + offset) % 7;
                div()
                    .flex_1()
                    .flex()
                    .justify_center()
                    .ui_xs()
                    .text_color(t.ink_3)
                    .child(tr(&format!("vault-calendar-weekday-{day}")))
            }))
    }

    fn day_state(&self, date: Date) -> String {
        match self.notes.get(&date) {
            Some(day) if day.open_tasks > 0 => t_args(
                "vault-calendar-note-tasks",
                &[("count", Arg::Int(day.open_tasks as i64))],
            ),
            Some(_) => tr("vault-calendar-note"),
            None => tr("vault-calendar-no-note"),
        }
    }

    fn day_label(&self, date: Date) -> String {
        t_args(
            "vault-calendar-day",
            &[
                ("date", Arg::Str(&day_name(date))),
                ("state", Arg::Str(&self.day_state(date))),
            ],
        )
    }

    fn day_cell(
        &self,
        index: usize,
        date: Date,
        today: Date,
        focused: bool,
        t: &Tokens,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let note = self.notes.get(&date).copied();
        let inside = self.month.contains(date);
        let cursor = date == self.cursor;
        let ink = match (inside, note.is_some()) {
            (false, _) => t.ink_4,
            (true, true) => t.ink,
            (true, false) => t.ink_2,
        };
        let tip: SharedString = self.day_label(date).into();
        let hover = t.card_3;
        div()
            .id(("calendar-day", index))
            .flex_1()
            .h(px(CELL))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .tooltip(move |_, cx| focus_kit::tooltip::Tooltip::view(tip.clone(), None, cx))
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.open(date, event.modifiers().control, cx);
                }),
            )
            .child(
                div()
                    .relative()
                    .size(px(DAY))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(size::RADIUS)
                    .border_1()
                    .border_color(if cursor && focused {
                        t.ink
                    } else if date == today {
                        t.ink_3
                    } else {
                        t.bg.opacity(0.)
                    })
                    .when(note.is_some() && inside, |this| this.bg(t.card_2))
                    .when(cursor && !focused, |this| this.bg(t.card_3))
                    .hover(move |style| style.bg(hover))
                    .ui_sm()
                    .text_color(ink)
                    .when(date == today || note.is_some(), |this| {
                        this.font_weight(FontWeight::SEMIBOLD)
                    })
                    .child(date.day.to_string())
                    .when(note.is_some_and(|n| n.open_tasks > 0), |this| {
                        this.child(
                            div()
                                .absolute()
                                .bottom(px(2.))
                                .size(px(TASK_DOT))
                                .rounded_full()
                                .bg(if inside { t.warn } else { t.ink_4 }),
                        )
                    }),
            )
            .into_any_element()
    }

    fn status(&self, t: &Tokens) -> impl IntoElement {
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(size::S3)
            .py(size::S2)
            .text_start()
            .child(
                div()
                    .ui_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.ink_2)
                    .child(day_name(self.cursor)),
            )
            .child(
                div()
                    .ui_sm()
                    .text_color(t.ink_3)
                    .child(self.day_state(self.cursor)),
            )
    }
}

fn day_name(date: Date) -> String {
    focus_i18n::format_date_at(date.days() * 86_400, 0)
}

impl Render for Calendar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        focus_kit::draws::count("calendar");
        let t = *cx.tokens();
        let today = (self.clock)();
        let focused = self.focus.is_focused(window);
        focus_kit::keyboard::name_focus(&self.focus, "calendar", cx);
        let weeks = self.month.weeks(self.week_start());
        let mut cells = Vec::with_capacity(weeks.len());
        for (row, week) in weeks.iter().enumerate() {
            let days: Vec<AnyElement> = week
                .iter()
                .enumerate()
                .map(|(col, date)| self.day_cell(row * 7 + col, *date, today, focused, &t, cx))
                .collect();
            cells.push(div().flow_row().px(size::S2).children(days));
        }
        div()
            .id("calendar")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &ToLeft, _, cx| this.move_visual(true, cx)))
            .on_action(cx.listener(|this, _: &ToRight, _, cx| this.move_visual(false, cx)))
            .on_action(cx.listener(|this, _: &WeekBefore, _, cx| this.move_by(-7, cx)))
            .on_action(cx.listener(|this, _: &WeekAfter, _, cx| this.move_by(7, cx)))
            .on_action(cx.listener(|this, _: &MonthBefore, _, cx| this.move_months(-1, cx)))
            .on_action(cx.listener(|this, _: &MonthAfter, _, cx| this.move_months(1, cx)))
            .on_action(cx.listener(|this, _: &YearBefore, _, cx| this.move_months(-12, cx)))
            .on_action(cx.listener(|this, _: &YearAfter, _, cx| this.move_months(12, cx)))
            .on_action(cx.listener(|this, _: &WeekFirst, _, cx| this.week_edge(false, cx)))
            .on_action(cx.listener(|this, _: &WeekLast, _, cx| this.week_edge(true, cx)))
            .on_action(cx.listener(|this, _: &OpenDay, _, cx| this.open(this.cursor, false, cx)))
            .on_action(
                cx.listener(|this, _: &OpenDayInTab, _, cx| this.open(this.cursor, true, cx)),
            )
            .size_full()
            .flex()
            .flex_col()
            .bg(t.bg)
            .child(self.header(&t, cx))
            .child(self.weekday_row(&t))
            .children(cells)
            .child(self.status(&t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use focus_core::OpenOptions;
    use std::path::PathBuf;

    fn date(year: i32, month: u32, day: u32) -> Date {
        Date { year, month, day }
    }

    fn month(year: i32, month: u32) -> Month {
        Month { year, month }
    }

    #[test]
    fn days_count_from_the_epoch_both_ways() {
        assert_eq!(date(1970, 1, 1).days(), 0);
        assert_eq!(date(2000, 3, 1).days(), 11_017);
        assert_eq!(date(1969, 12, 31).days(), -1);
        for days in -800_000..800_000i64 {
            if days % 997 == 0 {
                assert_eq!(Date::from_days(days).days(), days);
            }
        }
        assert_eq!(date(2024, 2, 28).plus(1), date(2024, 2, 29));
        assert_eq!(date(2023, 2, 28).plus(1), date(2023, 3, 1));
        assert_eq!(date(2026, 12, 31).plus(1), date(2027, 1, 1));
        assert_eq!(date(2027, 1, 1).plus(-1), date(2026, 12, 31));
    }

    #[test]
    fn weekdays_agree_with_the_date_names() {
        assert_eq!(date(1970, 1, 1).weekday(), Weekday::Thursday);
        assert_eq!(date(2026, 12, 17).weekday(), Weekday::Thursday);
        assert_eq!(date(2024, 2, 29).weekday(), Weekday::Thursday);
        assert_eq!(date(2000, 1, 1).weekday(), Weekday::Saturday);
        for days in (-40_000..40_000).step_by(13) {
            let day = Date::from_days(days);
            let name = crate::notes::format_date("dddd", day, MIDNIGHT);
            assert_eq!(format!("{:?}", day.weekday()), name, "{day:?}");
        }
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        assert!(leap_year(2024));
        assert!(leap_year(2000));
        assert!(!leap_year(1900));
        assert!(!leap_year(2026));
        assert_eq!(month(2024, 2).day_count(), 29);
        assert_eq!(month(2100, 2).day_count(), 28);
        assert_eq!(month(2000, 2).day_count(), 29);
        assert_eq!(month(2026, 4).day_count(), 30);
        assert_eq!(month(2026, 12).day_count(), 31);
    }

    #[test]
    fn months_step_across_years() {
        assert_eq!(month(2026, 12).plus(1), month(2027, 1));
        assert_eq!(month(2026, 1).plus(-1), month(2025, 12));
        assert_eq!(month(2026, 5).plus(-17), month(2024, 12));
        assert_eq!(month(2026, 3).plus(12), month(2027, 3));
        assert_eq!(month(2024, 2).day(31), date(2024, 2, 29));
        assert_eq!(month(2025, 2).day(31), date(2025, 2, 28));
        assert_eq!(month(2025, 2).day(0), date(2025, 2, 1));
    }

    #[test]
    fn a_month_starting_on_the_week_start_has_no_leading_days() {
        let weeks = month(2026, 2).weeks(Weekday::Sunday);
        assert_eq!(weeks.len(), 4);
        assert_eq!(weeks[0][0], date(2026, 2, 1));
        assert_eq!(weeks[3][6], date(2026, 2, 28));
        let weeks = month(2026, 2).weeks(Weekday::Monday);
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0][0], date(2026, 1, 26));
        assert_eq!(weeks[0][6], date(2026, 2, 1));
        assert_eq!(weeks[4][6], date(2026, 3, 1));
    }

    #[test]
    fn the_grid_follows_the_week_start() {
        let december = month(2026, 12);
        assert_eq!(december.first().weekday(), Weekday::Tuesday);
        let sunday = december.weeks(Weekday::Sunday);
        assert_eq!(sunday[0][0], date(2026, 11, 29));
        assert_eq!(sunday[0][2], date(2026, 12, 1));
        assert_eq!(sunday.len(), 5);
        assert_eq!(sunday[4][6], date(2027, 1, 2));
        let monday = december.weeks(Weekday::Monday);
        assert_eq!(monday[0][0], date(2026, 11, 30));
        assert_eq!(monday[4][6], date(2027, 1, 3));
        let saturday = december.weeks(Weekday::Saturday);
        assert_eq!(saturday[0][0], date(2026, 11, 28));
        assert_eq!(saturday[0][3], date(2026, 12, 1));
        assert_eq!(saturday.len(), 5);
        for start in Weekday::ALL {
            for week in december.weeks(start) {
                assert_eq!(week[0].weekday(), start);
                assert_eq!(week[6].days() - week[0].days(), 6);
            }
        }
    }

    #[test]
    fn a_month_can_span_six_weeks() {
        let weeks = month(2026, 8).weeks(Weekday::Sunday);
        assert_eq!(month(2026, 8).first().weekday(), Weekday::Saturday);
        assert_eq!(weeks.len(), 6);
        assert_eq!(weeks[5][1], date(2026, 8, 31));
        let leap = month(2024, 2).weeks(Weekday::Monday);
        assert_eq!(leap.len(), 5);
        assert!(leap.iter().flatten().any(|d| *d == date(2024, 2, 29)));
    }

    #[test]
    fn the_week_starts_with_the_language() {
        assert_eq!(Weekday::of_language("en"), Weekday::Sunday);
        assert_eq!(Weekday::of_language("fr"), Weekday::Monday);
        assert_eq!(Weekday::of_language("ar"), Weekday::Saturday);
        assert_eq!(Weekday::of_language("zh-CN"), Weekday::Monday);
        assert_eq!(Weekday::of_language("de_DE"), Weekday::Monday);
    }

    fn vault_with(name: &str, files: &[(&str, &str)]) -> Arc<Vault> {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/focus-view-vault-tests")
            .join(name);
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("vault");
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        std::fs::create_dir_all(&root).unwrap();
        Vault::open(
            &root,
            OpenOptions {
                cache_dir: dir.join("cache"),
                ignore: Vec::new(),
                watch: false,
            },
        )
        .unwrap()
    }

    #[test]
    fn daily_notes_are_found_with_the_folder_and_the_format() {
        let vault = vault_with(
            "calendar-find",
            &[
                ("Journal/2026-12-01.md", "# Monday\n"),
                (
                    "Journal/2026-12-17.md",
                    "- [ ] call\n- [x] done\n- [ ] write\n",
                ),
                ("Journal/17 December 2026.md", "other format\n"),
                ("2026-12-02.md", "outside the folder\n"),
                ("Journal/Sub/2026-12-03.md", "below the folder\n"),
                ("Journal/2027-01-02.md", "- [x] finished\n"),
            ],
        );
        let days = month(2026, 12).weeks(Weekday::Monday).concat();
        let found = daily_notes(&vault, "Journal/", "YYYY-MM-DD", days.clone());
        let mut dates: Vec<Date> = found.keys().copied().collect();
        dates.sort();
        assert_eq!(
            dates,
            [date(2026, 12, 1), date(2026, 12, 17), date(2027, 1, 2)]
        );
        assert_eq!(found[&date(2026, 12, 17)].open_tasks, 2);
        assert_eq!(found[&date(2026, 12, 1)].open_tasks, 0);
        assert_eq!(found[&date(2027, 1, 2)].open_tasks, 0);
        assert_eq!(
            found[&date(2026, 12, 1)].note,
            vault
                .note_by_path(Path::new("Journal/2026-12-01.md"))
                .unwrap()
        );
        let named = daily_notes(&vault, "Journal", "D MMMM YYYY", days.clone());
        assert_eq!(
            named.keys().copied().collect::<Vec<_>>(),
            [date(2026, 12, 17)]
        );
        let root = daily_notes(&vault, "", "", days);
        assert_eq!(
            root.keys().copied().collect::<Vec<_>>(),
            [date(2026, 12, 2)]
        );
    }

    #[test]
    fn a_day_opens_its_note_or_creates_it_from_the_template() {
        let vault = vault_with(
            "calendar-open",
            &[
                ("Daily/2026-12-01.md", "kept as it is\n"),
                ("Templates/Day.md", "# {{title}}\n\n{{date:dddd}}\n"),
            ],
        );
        let template = vault.note_by_path(Path::new("Templates/Day.md"));
        let noon = Time {
            hour: 12,
            minute: 0,
        };
        let first = date(2026, 12, 1);
        let existing = vault
            .note_by_path(Path::new("Daily/2026-12-01.md"))
            .unwrap();
        let opened =
            crate::notes::daily_note(&vault, "Daily", "YYYY-MM-DD", first, noon, template).unwrap();
        assert_eq!(opened, (existing, false));
        assert_eq!(vault.read(existing).unwrap(), "kept as it is\n");
        let later = date(2027, 1, 4);
        assert!(daily_notes(&vault, "Daily", "YYYY-MM-DD", [later]).is_empty());
        let (created, new) =
            crate::notes::daily_note(&vault, "Daily", "YYYY-MM-DD", later, noon, template).unwrap();
        assert!(new);
        assert_eq!(vault.read(created).unwrap(), "# 2027-01-04\n\nMonday\n");
        let found = daily_notes(&vault, "Daily", "YYYY-MM-DD", [first, later]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[&later].note, created);
    }
}
