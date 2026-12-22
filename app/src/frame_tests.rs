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

#[derive(Default)]
struct Cost {
    ms: Vec<f64>,
    allocations: Vec<usize>,
    drawn: BTreeMap<&'static str, usize>,
}

impl Cost {
    fn drawn(&self, view: &str) -> usize {
        self.drawn.get(view).copied().unwrap_or(0)
    }

    fn line(&self, label: &str) -> String {
        let at = |values: &[f64], share: f64| {
            let mut sorted = values.to_vec();
            sorted.sort_by(f64::total_cmp);
            sorted[((sorted.len() - 1) as f64 * share).round() as usize]
        };
        let allocations: Vec<f64> = self.allocations.iter().map(|&n| n as f64).collect();
        let drawn: Vec<String> = self
            .drawn
            .iter()
            .map(|(view, n)| format!("{view} {n}"))
            .collect();
        format!(
            "{label:<28} median {:6.2} ms  p95 {:6.2} ms  max {:6.2} ms  {:7.0} allocations  {}",
            at(&self.ms, 0.5),
            at(&self.ms, 0.95),
            at(&self.ms, 1.),
            at(&allocations, 0.5),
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
        focus_kit::draws::take();
        for step in 0..times {
            let allocated = crate::profile::allocations();
            let start = Instant::now();
            gesture(self, step);
            self.cx.run_until_parked();
            cost.ms.push(start.elapsed().as_secs_f64() * 1000.);
            cost.allocations
                .push(crate::profile::allocations() - allocated);
        }
        cost.drawn = focus_kit::draws::take();
        cost
    }

    fn wheel(&mut self, at: Point<Pixels>, pixels: f32) {
        self.cx.simulate_event(gpui::ScrollEvent {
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
    let mut lines = Vec::new();
    for (label, path) in [("200 lines", SHORT), ("10000 lines", LONG)] {
        bench.open(path, ViewMode::Live);
        let middle = center(&mut bench);
        let cost = bench.measure(60, |bench, _| bench.wheel(middle, -40.));
        lines.push(cost.line(&format!("scroll live {label}")));
        let cost = bench.measure(60, |bench, _| bench.wheel(middle, 40.));
        lines.push(cost.line(&format!("scroll back {label}")));
        let at = bench.point_of("Paragraph 2:");
        bench.cx.simulate_click(at, Modifiers::default());
        let cost = bench.measure(40, |bench, _| bench.cx.simulate_input("a"));
        lines.push(cost.line(&format!("key live {label}")));
        bench.open(path, ViewMode::Source);
        bench.update(|shell, window, cx| shell.focus_content(window, cx));
        let cost = bench.measure(40, |bench, _| bench.cx.simulate_input("a"));
        lines.push(cost.line(&format!("key source {label}")));
        bench.update(|shell, window, cx| shell.set_view(ViewMode::Live, window, cx));
    }
    let cost = bench.measure(60, |bench, step| {
        let at = IN_TREE + point(px(0.), px(24. * (step % 12) as f32));
        bench.cx.simulate_mouse_move(at, None, Modifiers::default());
    });
    lines.push(cost.line("hover the tree"));
    let cost = bench.measure(60, |bench, step| {
        bench.wheel(IN_TREE, if step % 20 < 10 { -24. } else { 24. })
    });
    lines.push(cost.line("scroll the tree"));
    let cost = bench.measure(40, |bench, step| {
        bench.update(|shell, window, cx| shell.activate(step % 2, window, cx))
    });
    lines.push(cost.line("switch tabs"));
    let cost = bench.measure(40, |bench, step| {
        bench.update(|shell, _, cx| {
            shell.layout.left_w = px(260. + (step % 20) as f32 * 4.);
            cx.notify();
        })
    });
    lines.push(cost.line("drag the left handle"));
    let cost = bench.measure(40, |bench, _| bench.update(|_, _, cx| cx.notify()));
    lines.push(cost.line("notify the window"));
    println!("{}", lines.join("\n"));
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
