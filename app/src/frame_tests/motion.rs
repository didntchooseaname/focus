//! Panels, tabs and overlays on their way to their place.

use super::*;
use crate::groups::{TabItem, TabMenu};

const FRAME: Duration = Duration::from_millis(16);

impl Bench {
    fn moving(name: &str) -> Bench {
        let mut bench = Bench::new(name);
        bench.open(SHORT, ViewMode::Live);
        bench
            .cx
            .update(|_, cx| focus_kit::fade::set_animate(true, cx));
        bench
    }

    /// The next frame, this long after the last one.
    fn frame(&mut self, after: Duration) {
        self.cx.executor().advance_clock(after);
        self.cx.update(|window, cx| window.simulate_next_frame(cx));
        self.cx.run_until_parked();
    }

    fn change(
        &mut self,
        change: impl FnOnce(&mut Shell, &mut gpui::Window, &mut gpui::Context<Shell>),
    ) {
        self.update(|shell, window, cx| {
            change(shell, window, cx);
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    /// Where the middle of the window starts and how wide it is, by its tabs.
    fn middle(&mut self) -> (f32, f32) {
        self.update(|shell, _, _| {
            let bounds = shell.tab_scroll[0].bounds();
            (bounds.origin.x.into(), bounds.size.width.into())
        })
    }

    fn tab(&mut self, ix: usize) -> (f32, f32) {
        self.update(|shell, _, _| {
            let bounds = shell.tab_scroll[0].bounds_for_item(ix).expect("a tab");
            (bounds.origin.x.into(), bounds.size.width.into())
        })
    }

    fn painted(&mut self) -> usize {
        self.cx.update(|window, _| window.painted().len())
    }

    fn overlay_shown(&mut self) -> bool {
        self.update(|shell, _, _| shell.overlay_drawn())
    }
}

#[test]
fn panels_slide_to_their_place() {
    let mut bench = Bench::moving("slide");
    let (start, width) = bench.middle();
    assert!(start > 100., "the left panel is open");
    bench.change(|shell, _, _| shell.layout.left_open = false);
    assert_eq!(bench.middle(), (start, width), "it starts from its place");
    let mut last = start;
    for step in 0..4 {
        bench.frame(FRAME);
        let (now, wide) = bench.middle();
        assert!(now < last && now > 0., "step {step}: {now} after {last}");
        let end = now + wide;
        assert!(
            (end - start - width).abs() < 1.,
            "step {step}: the right side of the note moved from {} to {end}",
            start + width
        );
        last = now;
    }
    bench.frame(focus_kit::motion::SLIDE);
    assert_eq!(bench.middle().0, 0.);
    bench.settle();
    bench.agrees("the left panel closed");

    bench.change(|shell, _, _| shell.layout.left_open = true);
    bench.frame(FRAME * 2);
    let (half, _) = bench.middle();
    assert!(half > 0. && half < start);
    bench.change(|shell, _, _| shell.layout.left_open = false);
    let (turned, _) = bench.middle();
    assert!((turned - half).abs() < 1., "it turns back from where it is");
    bench.frame(focus_kit::motion::SLIDE);
    assert_eq!(bench.middle().0, 0.);

    let before = bench.middle().1;
    bench.change(|shell, _, _| shell.layout.right_open = false);
    bench.frame(FRAME * 2);
    assert!(bench.middle().1 > before);
    bench.frame(focus_kit::motion::SLIDE);
    bench.settle();
    bench.agrees("both side panels closed");
}

#[test]
fn nothing_moves_with_reduced_motion() {
    let mut bench = Bench::moving("still");
    bench
        .cx
        .update(|_, cx| focus_kit::fade::set_animate(false, cx));
    bench.change(|shell, _, _| shell.layout.left_open = false);
    assert_eq!(bench.middle().0, 0.);
    bench.open(LONG, ViewMode::Reading);
    let (at, wide) = bench.tab(1);
    assert!(wide >= f32::from(focus_kit::size::TAB_MIN));
    bench.change(|shell, window, cx| shell.close_tab(0, window, cx));
    assert_eq!(bench.tab(0).0, 0., "the tab at {at} took the place at once");
    bench.change(|shell, window, cx| shell.open_palette("", window, cx));
    bench.change(|shell, window, cx| shell.close_overlay(window, cx));
    assert!(!bench.overlay_shown());
}

#[test]
fn tabs_widen_as_they_open_and_narrow_as_they_close() {
    let mut bench = Bench::moving("tabs");
    let (first, wide) = bench.tab(0);
    bench.change(|shell, window, cx| {
        let library = shell.library.clone().expect("a vault");
        let long = library.note_by_path(Path::new(LONG)).expect("the note");
        shell.open_note(long, true, window, cx);
    });
    bench.frame(FRAME);
    let (at, opening) = bench.tab(1);
    assert_eq!(at, first + wide);
    assert!(opening > 0. && opening < 120., "{opening} wide at first");
    bench.frame(focus_kit::motion::SLIDE);
    let (_, open) = bench.tab(1);
    assert!(open >= 120.);
    bench.settle();

    bench.change(|shell, window, cx| shell.close_tab(0, window, cx));
    assert_eq!(
        bench.tab(1),
        (first + wide, open),
        "it starts from its place"
    );
    bench.frame(FRAME * 2);
    let (sliding, still) = bench.tab(1);
    assert!(sliding > first && sliding < first + wide);
    assert_eq!(still, open);
    bench.frame(focus_kit::motion::SLIDE);
    assert_eq!(bench.tab(0), (first, open));
    bench.settle();
    bench.agrees("the first tab closed");
}

#[test]
fn an_overlay_fades_out_and_lets_the_pointer_through() {
    let mut bench = Bench::moving("fade");
    bench.open(LONG, ViewMode::Reading);
    bench.settle();
    let active = |bench: &mut Bench| bench.update(|shell, _, _| shell.active);
    assert_eq!(active(&mut bench), Some(1));
    let (x, wide) = bench.tab(0);
    let on_first = point(px(x + wide / 2.), px(8.)) + {
        let top = bench.update(|shell, _, _| shell.tab_scroll[0].bounds().origin.y);
        point(px(0.), top)
    };

    bench.change(|shell, window, cx| shell.open_palette("", window, cx));
    bench.frame(focus_kit::motion::SLIDE);
    bench.settle();
    bench.change(|shell, window, cx| shell.close_overlay(window, cx));
    assert!(bench.overlay_shown());
    bench.frame(FRAME);
    assert!(bench.overlay_shown());
    bench.frame(focus_kit::motion::FADE);
    assert!(!bench.overlay_shown());
    bench.agrees("the palette closed");
    assert_eq!(active(&mut bench), Some(1));

    bench.change(|shell, window, cx| shell.open_palette("", window, cx));
    bench.settle();
    bench.change(|shell, window, cx| shell.close_overlay(window, cx));
    bench.frame(FRAME);
    assert!(bench.overlay_shown());
    bench.cx.simulate_click(on_first, Modifiers::default());
    assert_eq!(active(&mut bench), Some(0), "the press reached the tab");
    assert!(!bench.overlay_shown());
}

#[test]
fn a_menu_keeps_its_rows_as_it_fades() {
    let mut bench = Bench::moving("menu");
    let bare = bench.painted();
    let item = bench.update(|shell, _, _| TabItem::Note(shell.tabs[0].entity_id()));
    let (x, y) = (px(300.), px(60.));
    let second = false;
    bench.change(|shell, window, cx| {
        shell.open_tab_menu(TabMenu { second, item, x, y }, window, cx)
    });
    bench.frame(focus_kit::motion::FADE);
    bench.settle();
    let open = bench.painted();
    assert!(open > bare);
    bench.change(|shell, window, cx| shell.close_overlay(window, cx));
    assert_eq!(bench.painted(), open);
    bench.frame(focus_kit::motion::FADE);
    assert_eq!(bench.painted(), bare);
}
