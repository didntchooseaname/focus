//! What one gesture costs the interface thread: the views drawn, the time and the allocations.
//! `cargo test --profile frames -p focus frame_costs -- --ignored --nocapture` prints the figures.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};

use crate::editor::{Load, ViewMode};
use crate::library::Library;
use crate::shell::Shell;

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
        let mut bench = Bench { shell, cx };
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

    fn measure(&mut self, times: usize, mut gesture: impl FnMut(&mut Bench, usize)) -> Cost {
        self.settle();
        let mut cost = Cost::default();
        let counter = Instructions::count();
        let ran = || counter.as_ref().map_or(0, Instructions::now);
        focus_kit::draws::take();
        for step in 0..times {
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
        let wanted = std::env::var("FOCUS_BENCH").unwrap_or_default();
        if label.contains(&wanted) {
            let times = std::env::var("FOCUS_BENCH_TIMES")
                .ok()
                .and_then(|times| times.parse().ok())
                .unwrap_or(times);
            println!("{}", self.measure(times, gesture).line(label));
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
