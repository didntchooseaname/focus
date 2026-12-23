//! What one gesture costs the interface thread: the views drawn, the time and the allocations.
//! `cargo test --profile frames -p focus frame_costs -- --ignored --nocapture` prints the figures.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};

use crate::editor::{Load, ViewMode};
use crate::library::Library;
use crate::process_state::Process;
use crate::settings::schema::Value;
use crate::shell::{BottomTab, LeftTab, RightTab, Shell};

mod motion;
mod typing;

const SHORT: &str = "Bench/200 lines.md";
const LONG: &str = "Bench/10000 lines.md";

fn note(lines: usize) -> String {
    let mut out: Vec<String> = ["---", "title: Bench note", "tags:", "  - bench", "---", ""]
        .map(String::from)
        .to_vec();
    let mut i = 0;
    while out.len() < lines {
        i += 1;
        match i % 6 {
            1 => out.extend([format!("## Section {i}"), String::new()]),
            2 => out.extend([
                format!("Paragraph {i}: the quick brown fox jumps over the lazy dog while [[Link {i}]] points elsewhere and `code {i}` stays inline."),
                String::new(),
            ]),
            3 => out.extend([
                format!("- item {i} **bold** and *italic*"),
                format!("- item {} with a [link](https://example.test/{i})", i + 1),
                String::new(),
            ]),
            4 => out.extend([
                "| Name | Value |".into(),
                "|---|---|".into(),
                format!("| row {i} | {} |", i * 7),
                String::new(),
            ]),
            5 => out.extend(["```bash".into(), format!("echo line {i}"), "```".into(), String::new()]),
            _ => out.extend([format!("- [ ] task {i}"), format!("- [x] task {}", i + 1), String::new()]),
        }
    }
    out.truncate(lines);
    out.join("\n") + "\n"
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("a folder under target/");
    for entry in std::fs::read_dir(from).expect("the fixture listed") {
        let entry = entry.expect("an entry of the fixture");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("a fixture file copied");
        }
    }
}

fn library(name: &str) -> Library {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let root = base.join("target/test-tmp/frames").join(name);
    let _ = std::fs::remove_dir_all(&root);
    let vault = root.join("vault");
    copy(&base.join("fixtures/demo-vault"), &vault);
    std::fs::create_dir_all(vault.join("Bench")).expect("the folder of the bench notes");
    std::fs::write(vault.join(SHORT), note(200)).expect("the short note");
    std::fs::write(vault.join(LONG), note(10_000)).expect("the long note");
    Library::open_in(
        &vault,
        root.join("cache"),
        Vec::new(),
        focus_core::ExternalLinks::Skip,
        None,
    )
    .expect("the vault opened")
}

#[cfg(all(unix, not(target_os = "macos")))]
fn context() -> TestAppContext {
    let text = Arc::new(gpui_wgpu::CosmicTextSystem::new("Inter"));
    TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, text)
}

#[cfg(not(all(unix, not(target_os = "macos"))))]
fn context() -> TestAppContext {
    TestAppContext::build(gpui::TestDispatcher::new(0), None)
}

struct Bench {
    shell: Entity<Shell>,
    cx: &'static mut VisualTestContext,
    _process: Process,
}

/// The instructions this thread runs, which other programs do not change as they do the time.
#[cfg(target_os = "linux")]
struct Instructions(std::fs::File);

#[cfg(target_os = "linux")]
impl Instructions {
    fn count() -> Option<Instructions> {
        use std::os::fd::FromRawFd as _;
        const HARDWARE: u32 = 0;
        const INSTRUCTIONS: u64 = 1;
        const IN_USER_SPACE: u64 = 1 << 5 | 1 << 6;
        // The first version of perf_event_attr: type, size, config, period, sample type,
        // read format, flags, and what this count leaves at zero.
        let size = size_of::<[u64; 8]>() as u32;
        let head = u64::from_ne_bytes(in_one_word(HARDWARE, size));
        let attributes: [u64; 8] = [head, INSTRUCTIONS, 0, 0, 0, IN_USER_SPACE, 0, 0];
        // SAFETY: the kernel reads the 64 bytes announced by `size`, and the descriptor it
        // returns belongs to this file alone.
        unsafe {
            let fd = libc::syscall(libc::SYS_perf_event_open, attributes.as_ptr(), 0, -1, -1, 0);
            (fd >= 0).then(|| Instructions(std::fs::File::from_raw_fd(fd as i32)))
        }
    }

    fn now(&self) -> u64 {
        use std::io::Read as _;
        let mut count = [0; 8];
        let read = (&self.0).read(&mut count);
        read.map_or(0, |_| u64::from_ne_bytes(count))
    }
}

#[cfg(target_os = "linux")]
fn in_one_word(first: u32, second: u32) -> [u8; 8] {
    let ([a, b, c, d], [e, f, g, h]) = (first.to_ne_bytes(), second.to_ne_bytes());
    [a, b, c, d, e, f, g, h]
}

#[cfg(not(target_os = "linux"))]
struct Instructions;

#[cfg(not(target_os = "linux"))]
impl Instructions {
    fn count() -> Option<Instructions> {
        None
    }

    fn now(&self) -> u64 {
        0
    }
}

/// What the interface thread did, without the tasks that run beside it in the application.
#[derive(Clone, Copy, Default)]
struct Work {
    ms: f64,
    instructions: u64,
    allocations: usize,
}

#[derive(Default)]
struct Cost {
    each: Vec<Work>,
    drawn: BTreeMap<&'static str, usize>,
}

impl Cost {
    fn drawn(&self, view: &str) -> usize {
        self.drawn.get(view).copied().unwrap_or(0)
    }

    fn line(&self, label: &str) -> String {
        let at = |figure: fn(&Work) -> f64, share: f64| {
            let mut sorted: Vec<f64> = self.each.iter().map(figure).collect();
            sorted.sort_by(f64::total_cmp);
            sorted[((sorted.len() - 1) as f64 * share).round() as usize]
        };
        let drawn: Vec<String> = self
            .drawn
            .iter()
            .map(|(view, n)| format!("{view} {n}"))
            .collect();
        format!(
            "{label:<28} median {:6.2} ms  p95 {:6.2} ms  max {:6.2} ms  {:7.1} M instructions  {:7.0} allocations  {}",
            at(|work| work.ms, 0.5),
            at(|work| work.ms, 0.95),
            at(|work| work.ms, 1.),
            at(|work| work.instructions as f64 / 1e6, 0.5),
            at(|work| work.allocations as f64, 0.5),
            drawn.join(", ")
        )
    }
}

impl Bench {
    fn new(name: &str) -> Bench {
        Bench::with(name, Process::shared())
    }

    /// For a test that changes what the whole process shares.
    fn alone(name: &str) -> Bench {
        Bench::with(name, Process::alone())
    }

    fn with(name: &str, process: Process) -> Bench {
        let cx: &'static mut TestAppContext = Box::leak(Box::new(context()));
        cx.update(|cx| {
            gpui_component::init(cx);
            focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
            crate::actions::bind(cx);
            focus_view_reading::bind(cx);
            focus_view_ai::bind(cx);
            focus_view_vault::bind(cx);
        });
        let library = library(name);
        let (shell, cx) = cx.add_window_view(|window, cx| {
            let (store, _) = crate::session::Store::load(true);
            Shell::new(None, Vec::new(), true, store, window, cx)
        });
        let mut bench = Bench {
            shell,
            cx,
            _process: process,
        };
        bench.update(|shell, window, cx| {
            cx.set_smooth_wheel_scrolling(false);
            cx.set_kinetic_scrolling(false);
            shell.screen = crate::shell::Screen::Workspace;
            shell.vault_loaded(library, window, cx);
        });
        bench.settle();
        bench
    }

    fn update<R>(
        &mut self,
        change: impl FnOnce(&mut Shell, &mut gpui::Window, &mut gpui::Context<Shell>) -> R,
    ) -> R {
        let shell = self.shell.clone();
        self.cx
            .update(|window, cx| shell.update(cx, |shell, cx| change(shell, window, cx)))
    }

    fn settle(&mut self) {
        for _ in 0..200 {
            self.cx.run_until_parked();
            let ran = self.cx.update(|window, cx| window.simulate_next_frame(cx));
            self.cx.run_until_parked();
            if ran == 0 && self.update(|shell, _, cx| shell.settled(cx)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn open(&mut self, path: &str, view: ViewMode) {
        self.update(|shell, window, cx| {
            let library = shell.library.clone().expect("a vault");
            let id = library
                .note_by_path(&PathBuf::from(path))
                .expect("the note listed");
            shell.open_note(id, true, window, cx);
        });
        self.settle();
        self.update(|shell, window, cx| {
            shell.set_view(view, window, cx);
            let editor = shell.active_editor().expect("a note open");
            assert!(
                matches!(editor.read(cx).load, Load::Ready),
                "the note was read"
            );
        });
        self.settle();
    }

    fn point_of(&mut self, text: &str) -> Point<Pixels> {
        self.update(|shell, _, cx| {
            let editor = shell.active_editor().expect("a note open");
            let bounds = editor
                .read(cx)
                .reading
                .read(cx)
                .script_text_bounds(text)
                .unwrap_or_else(|| panic!("{text:?} is drawn"));
            bounds.origin + point(px(4.), px(4.))
        })
    }

    fn measure(&mut self, times: usize, gesture: impl FnMut(&mut Bench, usize)) -> Cost {
        self.measure_after(times, |_| {}, gesture)
    }

    fn measure_after(
        &mut self,
        times: usize,
        mut before: impl FnMut(&mut Bench),
        mut gesture: impl FnMut(&mut Bench, usize),
    ) -> Cost {
        self.settle();
        let mut cost = Cost::default();
        let counter = Instructions::count();
        let ran = || counter.as_ref().map_or(0, Instructions::now);
        focus_kit::draws::take();
        for step in 0..times {
            before(self);
            let mut work = Work::default();
            let mut timed = |bench: &mut Bench, run: &mut dyn FnMut(&mut Bench) -> bool| {
                let (allocated, ran_before) = (crate::profile::allocations(), ran());
                let start = Instant::now();
                let more = run(bench);
                work.ms += start.elapsed().as_secs_f64() * 1000.;
                work.instructions += ran() - ran_before;
                work.allocations += crate::profile::allocations() - allocated;
                more
            };
            timed(self, &mut |bench| {
                gesture(bench, step);
                true
            });
            loop {
                while self.cx.dispatcher.tick(true) {}
                if !timed(self, &mut |bench| bench.cx.dispatcher.tick(false)) {
                    break;
                }
            }
            cost.each.push(work);
        }
        cost.drawn = focus_kit::draws::take();
        cost
    }

    /// Prints what a gesture costs. FOCUS_BENCH leaves out the gestures it does not name, and
    /// FOCUS_BENCH_TIMES repeats them more, for a profiler.
    fn figure(&mut self, label: &str, times: usize, gesture: impl FnMut(&mut Bench, usize)) {
        self.figure_after(label, times, |_| {}, gesture);
    }

    /// The same for a gesture that needs another one first, which is not counted.
    fn figure_after(
        &mut self,
        label: &str,
        times: usize,
        before: impl FnMut(&mut Bench),
        gesture: impl FnMut(&mut Bench, usize),
    ) {
        let wanted = std::env::var("FOCUS_BENCH").unwrap_or_default();
        if label.contains(&wanted) {
            let times = std::env::var("FOCUS_BENCH_TIMES")
                .ok()
                .and_then(|times| times.parse().ok())
                .unwrap_or(times);
            println!("{}", self.measure_after(times, before, gesture).line(label));
        }
    }

    fn send(&mut self, event: impl gpui::InputEvent) {
        self.cx
            .update(|window, cx| window.dispatch_event(event.to_platform_input(), cx));
    }

    fn point_to(&mut self, at: Point<Pixels>) {
        self.send(gpui::MouseMoveEvent {
            position: at,
            pressed_button: None,
            modifiers: Modifiers::default(),
        });
    }

    fn key(&mut self, key: &'static str) {
        let key = gpui::Keystroke::parse(key).expect("a key");
        self.cx
            .update(|window, cx| window.dispatch_keystroke(key, cx));
    }

    fn wheel(&mut self, at: Point<Pixels>, pixels: f32) {
        self.send(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(pixels))),
            ..Default::default()
        });
    }

    fn notch(&mut self, at: Point<Pixels>, lines: f32) {
        self.send(gpui::ScrollEvent {
            position: at,
            delta: gpui::ScrollDelta::Lines(point(0., lines)),
            ..Default::default()
        });
    }
}

impl Bench {
    /// The window as its kept views show it, then drawn again from scratch: they must agree.
    #[track_caller]
    fn agrees(&mut self, after: &str) {
        self.settle();
        let kept = self.cx.update(|window, _| window.painted());
        let anew = self.drawn_anew();
        assert!(
            kept.len() > 50,
            "{after}: only {} operations painted",
            kept.len()
        );
        if kept != anew {
            let only = |all: &[String], other: &[String]| -> String {
                let other: std::collections::HashSet<&String> = other.iter().collect();
                let missing = all.iter().filter(|one| !other.contains(one));
                missing.take(4).map(|one| format!("\n  {one}")).collect()
            };
            panic!(
                "{after}: {} operations kept, {} drawn anew, {} the time after\nonly kept:{}\nonly anew:{}",
                kept.len(),
                anew.len(),
                self.drawn_anew().len(),
                only(&kept, &anew),
                only(&anew, &kept),
            );
        }
    }

    fn drawn_anew(&mut self) -> Vec<String> {
        self.cx.update(|window, _| window.refresh());
        self.cx.run_until_parked();
        self.cx.update(|window, _| window.painted())
    }

    fn set(&mut self, key: &'static str, value: Value) {
        self.update(|shell, _, cx| shell.set_pref(key, value, cx));
    }

    /// Writes a note as another program would, and waits for the events the vault sends from
    /// its own thread.
    fn write(&mut self, path: &str, text: &str) {
        let library = self.update(|shell, _, _| shell.library.clone().expect("a vault"));
        let before = library.index().generation();
        match library.note_by_path(Path::new(path)) {
            Some(id) => drop(library.vault().write(id, text, None).expect("written")),
            None => drop(
                library
                    .vault()
                    .create_note(Path::new(path), text)
                    .expect("created"),
            ),
        }
        let heard = |bench: &mut Bench, wait: Duration| {
            std::thread::sleep(wait);
            bench.cx.run_until_parked();
            library.index().generation() != before
        };
        assert!((0..500).any(|_| heard(self, Duration::from_millis(2))));
        heard(self, Duration::from_millis(20));
    }

    fn show(&mut self, left: LeftTab, right: RightTab, bottom: BottomTab) {
        self.update(|shell, _, cx| {
            shell.layout.left_tab = left;
            shell.layout.right_tab = right;
            shell.layout.bottom_tab = bottom;
            shell.layout.bottom_open = true;
            cx.notify();
        });
    }
}

fn center(bench: &mut Bench) -> Point<Pixels> {
    bench.cx.update(|window, _| {
        let size = window.viewport_size();
        point(size.width / 2., size.height / 2.)
    })
}

const IN_TREE: Point<Pixels> = Point {
    x: px(120.),
    y: px(200.),
};

#[test]
#[ignore = "prints figures, checks nothing"]
fn frame_costs() {
    let mut bench = Bench::new("costs");
    for (label, path) in [("200 lines", SHORT), ("10000 lines", LONG)] {
        bench.open(path, ViewMode::Live);
        let middle = center(&mut bench);
        bench.figure(&format!("scroll live {label}"), 60, |bench, _| {
            bench.wheel(middle, -40.)
        });
        bench.figure(&format!("scroll back {label}"), 60, |bench, _| {
            bench.wheel(middle, 40.)
        });
        let at = bench.point_of("Paragraph 2:");
        bench.cx.simulate_click(at, Modifiers::default());
        bench.figure(&format!("key live {label}"), 40, |bench, _| bench.key("a"));
        // The clock stands still between keys: only a pause has the whole note read again.
        // Advancing it by a length of time runs the background work too, so the wait is left out
        // up to the last moment.
        let almost = crate::editor::REPARSE - Duration::from_millis(1);
        let typed = |bench: &mut Bench| {
            bench.key("a");
            bench.cx.run_until_parked();
            bench.cx.executor().advance_clock(almost);
        };
        bench.figure_after(&format!("pause {label}"), 20, typed, |bench, _| {
            bench.cx.dispatcher.advance_clock_to_next_timer();
        });
        // As a note is read in the application: the caret in it and the wheel gliding.
        bench.figure(&format!("scroll typed {label}"), 60, |bench, _| {
            bench.wheel(middle, -40.)
        });
        bench.cx.update(|_, cx| cx.set_smooth_wheel_scrolling(true));
        bench.figure(&format!("glide {label}"), 60, |bench, step| {
            if step % 8 == 0 {
                bench.notch(middle, -3.);
            } else {
                bench.cx.update(|window, cx| window.simulate_next_frame(cx));
            }
        });
        bench
            .cx
            .update(|_, cx| cx.set_smooth_wheel_scrolling(false));
        bench.open(path, ViewMode::Source);
        bench.update(|shell, window, cx| shell.focus_content(window, cx));
        bench.figure(&format!("key source {label}"), 40, |bench, _| {
            bench.key("a")
        });
        bench.update(|shell, window, cx| shell.set_view(ViewMode::Live, window, cx));
    }
    bench.figure("hover the tree", 60, |bench, step| {
        bench.point_to(IN_TREE + point(px(0.), px(24. * (step % 12) as f32)))
    });
    bench.figure("scroll the tree", 60, |bench, step| {
        bench.wheel(IN_TREE, if step % 20 < 10 { -24. } else { 24. })
    });
    bench.figure("switch tabs", 40, |bench, step| {
        bench.update(|shell, window, cx| shell.activate(step % 2, window, cx))
    });
    bench.figure("drag the left handle", 40, |bench, step| {
        bench.update(|shell, _, cx| {
            shell.layout.left_w = px(260. + (step % 20) as f32 * 4.);
            cx.notify();
        })
    });
    bench.figure("notify the window", 40, |bench, _| {
        bench.update(|_, _, cx| cx.notify())
    });
}

#[test]
fn a_bench_note_is_drawn_with_its_side_panels() {
    let mut bench = Bench::new("drawn");
    bench.open(SHORT, ViewMode::Live);
    let cost = bench.measure(1, |bench, _| bench.cx.update(|window, _| window.refresh()));
    for view in ["shell", "note", "tree"] {
        assert_eq!(cost.drawn(view), 1, "{view} drawn: {:?}", cost.drawn);
    }
}

/// The text once grew past its width, and shrank again when the margins of the sheet showed: a
/// paragraph wrapped back and forth as a panel moved.
#[test]
fn a_wider_note_never_has_narrower_text() {
    let mut bench = Bench::new("width");
    bench.open(SHORT, ViewMode::Live);
    let measure = bench.update(|shell, _, cx| {
        shell.layout.left_open = false;
        shell.layout.right_open = false;
        px(shell.prefs.read(cx).number("appearance.measure") as f32)
    });
    let mut last = px(0.);
    for window in (600..1100).step_by(10) {
        bench
            .cx
            .simulate_resize(gpui::size(px(window as f32), px(800.)));
        bench.settle();
        let text = bench.update(|shell, _, cx| {
            let editor = shell.active_editor().expect("a note open").read(cx);
            let bounds = editor.reading.read(cx).script_text_bounds("Paragraph 2:");
            bounds.expect("the paragraph drawn").size.width
        });
        assert!(text >= last, "{text} after {last} in a window of {window}");
        assert!(text <= measure, "{text} in a window of {window}");
        last = text;
    }
    assert_eq!(last, measure);
}

const PANELS: [(LeftTab, RightTab, BottomTab); 5] = [
    (LeftTab::Files, RightTab::Outline, BottomTab::Tasks),
    (LeftTab::Search, RightTab::Links, BottomTab::Broken),
    (LeftTab::Tags, RightTab::Info, BottomTab::Journal),
    (LeftTab::Bookmarks, RightTab::Ops, BottomTab::Tasks),
    (LeftTab::Calendar, RightTab::Ai, BottomTab::Broken),
];

fn read_note(step: usize) -> String {
    format!(
        "---\ntags: [fresh{step}]\n---\n# Fresh {step}\n\n## Part {step}\n\n[[Bench/200 lines]] and [[Nowhere {step}]]\n\n- [ ] do {step}\n"
    )
}

#[test]
fn kept_panels_follow_every_change() {
    let mut bench = Bench::alone("fresh");
    bench.set("ops.enabled", Value::Bool(true));
    bench.open("Bench/200 lines.md", ViewMode::Live);
    for (step, (left, right, bottom)) in PANELS.into_iter().enumerate() {
        let at = |what: &str| format!("{what}, with {left:?}, {right:?} and {bottom:?}");
        bench.show(left, right, bottom);
        bench.agrees(&at("shown"));
        bench.set("appearance.theme", Value::Choice(1));
        bench.agrees(&at("light theme"));
        bench.set("appearance.theme", Value::Choice(0));
        bench.set("appearance.density", Value::Choice(1));
        bench.agrees(&at("compact lists"));
        bench.set("appearance.density", Value::Choice(0));
        bench.set("appearance.ui_scale", Value::Number(110.));
        bench.agrees(&at("larger interface"));
        bench.set("appearance.ui_scale", Value::Number(100.));
        bench.write("Bench/Fresh.md", &read_note(step));
        bench.agrees(&at("a note that links here written"));
        let text = note(200).replace(
            "## Section 1",
            &format!("## Renamed {step}\n\n[[Lost {step}]]"),
        );
        bench.write(SHORT, &text);
        bench.agrees(&at("the open note written"));
        bench.open("Bench/Fresh.md", ViewMode::Reading);
        bench.agrees(&at("another note opened"));
        bench.update(|shell, window, cx| shell.activate(0, window, cx));
        bench.agrees(&at("the first tab again"));
        bench.point_to(IN_TREE);
        bench.agrees(&at("the pointer over the left panel"));
        bench.wheel(IN_TREE, -60.);
        bench.agrees(&at("the left panel scrolled"));
        let middle = center(&mut bench);
        bench.point_to(middle);
        bench.wheel(middle, -200.);
        bench.agrees(&at("the note scrolled"));
        bench.wheel(middle, 400.);
        let paragraph = bench.point_of("Paragraph 2:");
        bench.cx.simulate_click(paragraph, Modifiers::default());
        bench.cx.simulate_input("typed ");
        bench.agrees(&at("text typed"));
        bench.update(|shell, window, cx| shell.close_tab(1, window, cx));
        bench.agrees(&at("a tab closed"));
    }
}

/// A kept view is laid out on its own: it must fill its place as it does within its parent.
#[test]
fn a_kept_view_is_drawn_as_a_plain_one() {
    use crate::ops::OpsScreen;
    use crate::shell::Pane;
    let mut bench = Bench::new("plain");
    bench.set("ops.enabled", Value::Bool(true));
    bench.open(SHORT, ViewMode::Live);
    let mut wrong = Vec::new();
    let mut compare = |bench: &mut Bench, what: String| {
        bench.settle();
        let kept = bench.drawn_anew();
        crate::pieces::PLAIN.set(true);
        let plain = bench.drawn_anew();
        crate::pieces::PLAIN.set(false);
        bench.drawn_anew();
        let only = |all: &[String], other: &[String]| {
            let missing = all.iter().filter(|one| !other.contains(one));
            let short = |one: &String| one.replace(" (scaled)", "").chars().take(330).collect();
            missing
                .take(3)
                .map(short)
                .collect::<Vec<String>>()
                .join("\n    ")
        };
        if kept != plain {
            wrong.push(format!(
                "{what}: {} kept, {} plain\n  kept:\n    {}\n  plain:\n    {}",
                kept.len(),
                plain.len(),
                only(&kept, &plain),
                only(&plain, &kept),
            ));
        }
    };
    for (left, right, bottom) in PANELS {
        bench.show(left, right, bottom);
        compare(&mut bench, format!("{left:?}, {right:?} and {bottom:?}"));
    }
    for screen in [
        OpsScreen::Dashboard,
        OpsScreen::Hosts,
        OpsScreen::Findings,
        OpsScreen::Credentials,
        OpsScreen::Commands,
        OpsScreen::Report,
    ] {
        bench.update(|shell, window, cx| shell.show_pane(Pane::Ops(screen), window, cx));
        compare(&mut bench, format!("{screen:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[ignore = "changes the language of the whole process"]
fn frame_language() {
    let mut bench = Bench::alone("language");
    bench.set("ops.enabled", Value::Bool(true));
    bench.open(SHORT, ViewMode::Live);
    for (left, right, bottom) in PANELS {
        bench.show(left, right, bottom);
        for language in ["fr", "ar", "en"] {
            bench.update(|shell, window, cx| shell.apply_language(language, window, cx));
            bench.agrees(&format!(
                "{language}, with {left:?}, {right:?} and {bottom:?}"
            ));
        }
    }
}

#[test]
fn a_gesture_draws_only_the_views_it_changes() {
    let mut bench = Bench::new("spared");
    bench.open(SHORT, ViewMode::Live);
    let still = ["tree", "titlebar", "tabs"];
    let middle = center(&mut bench);
    let scrolled = bench.measure(3, |bench, _| bench.wheel(middle, -40.));
    assert_eq!(scrolled.drawn("note"), 3, "{:?}", scrolled.drawn);
    bench.point_to(IN_TREE);
    let hovered = bench.measure(3, |bench, step| {
        let at = IN_TREE + point(px(0.), px(24. * step as f32));
        bench.point_to(at);
    });
    assert!(hovered.drawn("tree") >= 2, "{:?}", hovered.drawn);
    for view in still {
        assert_eq!(scrolled.drawn(view), 0, "scrolling: {:?}", scrolled.drawn);
    }
    for view in ["note", "titlebar", "statusbar", "tabs", "outline"] {
        assert_eq!(hovered.drawn(view), 0, "hovering: {:?}", hovered.drawn);
    }
}

/// Allocations are the same on every machine, unlike times: a gesture that makes many more than
/// it did has lost something it kept from one frame to the next.
#[test]
#[cfg(all(unix, not(target_os = "macos")))]
fn a_gesture_allocates_no_more_than_it_did() {
    let mut bench = Bench::new("budget");
    bench.open(SHORT, ViewMode::Live);
    let middle = center(&mut bench);
    let mut over = Vec::new();
    let mut spend = |what: &str, most: usize, cost: Cost| {
        let mut each: Vec<usize> = cost.each.iter().map(|work| work.allocations).collect();
        each.sort_unstable();
        let median = each[each.len() / 2];
        println!("{what}: {median} allocations, {most} at most");
        if median > most {
            over.push(format!("{what}: {median} allocations, {most} at most"));
        }
    };
    let cost = bench.measure(9, |bench, _| bench.wheel(middle, -40.));
    spend("wheel in a note", 2900, cost);
    bench.wheel(middle, 4000.);
    bench.settle();
    let at = bench.point_of("Paragraph 2:");
    bench.cx.simulate_click(at, Modifiers::default());
    bench.key("a");
    let cost = bench.measure(9, |bench, _| bench.key("a"));
    spend("key in a note", 3800, cost);
    let cost = bench.measure(9, |bench, step| {
        bench.point_to(IN_TREE + point(px(0.), px(24. * (step % 12) as f32)))
    });
    spend("pointer over the tree", 2150, cost);
    let cost = bench.measure(9, |bench, _| bench.update(|_, _, cx| cx.notify()));
    spend("window drawn again", 2050, cost);
    assert!(over.is_empty(), "{}", over.join("\n"));
}
