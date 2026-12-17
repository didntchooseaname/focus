use std::path::Path;
use std::sync::Arc;

use std::time::Duration;

use focus_view_reading::ReadingView;
use focus_view_reading::view::Typesetting;
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div, prelude::FluentBuilder as _,
};

use crate::editing::{EditorBounds, EditorFont};
use crate::editor::{EditorOptions, Load, NoteEditor, ViewMode};
use crate::library::Library;

const NOTE: &str = "First frame.md";
const TEXT: &str = "# First frame\n\nA paragraph under the title.\n\n- one\n- two\n";
const MEASURE: f32 = 640.;

struct Host {
    reading: Entity<ReadingView>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.reading.clone())
    }
}

fn library(name: &str, text: &str) -> Arc<Library> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../target/test-tmp/live-view")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("vault");
    std::fs::create_dir_all(&notes).expect("a vault under target/");
    std::fs::write(notes.join(NOTE), text).expect("the note written");
    let library = Library::open_in(
        &notes,
        root.join("cache"),
        Vec::new(),
        focus_core::ExternalLinks::Skip,
        None,
    )
    .expect("the vault opened");
    Arc::new(library)
}

fn title_left(reading: &Entity<ReadingView>, cx: &mut gpui::VisualTestContext) -> f32 {
    cx.update(|_, cx| {
        reading
            .read(cx)
            .script_text_bounds("First frame")
            .map(|bounds| f32::from(bounds.left()))
            .expect("the title drawn")
    })
}

#[gpui::test]
fn a_note_drawn_for_the_first_time_is_in_its_place(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
    });
    let library = library("first-frame", TEXT);
    let built = {
        let id = library.note_by_path(Path::new(NOTE)).expect("listed");
        let meta = library.note(id).expect("its metadata");
        Arc::new(focus_view_reading::model::build_text(
            TEXT,
            Some(&meta),
            library.vault().as_ref(),
            None,
        ))
    };
    let (host, cx) = cx.add_window_view(|_, cx| {
        let reading = cx.new(|cx| {
            let mut reading = ReadingView::new(Typesetting::compact(MEASURE), cx);
            reading.set_live(true, cx);
            reading.set_sheet_width(Some(MEASURE + 96.), cx);
            reading.set_built(built, cx);
            reading
        });
        Host { reading }
    });
    let reading = cx.update(|_, cx| host.read(cx).reading.clone());
    let first = title_left(&reading, cx);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let settled = title_left(&reading, cx);
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    assert!(
        width > MEASURE + 96.,
        "the test window ({width} px) is wider than the sheet"
    );
    assert_eq!(
        first, settled,
        "the title moved from {first} to {settled} px after the first frame"
    );
    let centered = ((width - MEASURE) / 2.).round();
    assert!(
        (settled - centered).abs() <= 2.,
        "the title starts at {settled} px, the column at {centered} px"
    );
}

struct EditorHost {
    editor: Entity<NoteEditor>,
}

impl Render for EditorHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let editor = self.editor.read(cx);
        let ready = matches!(editor.load, Load::Ready);
        div()
            .size_full()
            .when(ready, |this| this.child(editor.reading.clone()))
    }
}

#[gpui::test]
fn the_plus_beside_a_block_opens_a_slash_line_below_it(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
    });
    let library = library("plus", TEXT);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let id = library.note_by_path(Path::new(NOTE)).expect("listed");
        let meta = library.note(id).expect("its metadata");
        let options = EditorOptions {
            view: ViewMode::Live,
            line_numbers: false,
            typesetting: Typesetting::compact(MEASURE),
            autosave: Duration::from_secs(60),
            wrap: true,
            tab_width: 4,
            font: EditorFont::from_choice(0),
            bounds: EditorBounds::default(),
            edit_in_place: true,
        };
        let editor = cx.new(|cx| {
            let mut editor = NoteEditor::new(meta, library.clone(), options, window, cx);
            editor.set_sheet_width(MEASURE + 96., cx);
            editor
        });
        cx.observe(&editor, |_, _, cx| cx.notify()).detach();
        EditorHost { editor }
    });
    let editor = cx.update(|_, cx| host.read(cx).editor.clone());
    cx.update(|window, cx| editor.update(cx, |editor, cx| editor.load(window, cx).detach()));
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let reading = cx.update(|_, cx| editor.read(cx).reading.clone());
    let paragraph = cx.update(|_, cx| {
        reading
            .read(cx)
            .script_text_bounds("A paragraph")
            .expect("the paragraph drawn")
    });
    let inside = paragraph.origin + gpui::point(gpui::px(20.), gpui::px(4.));
    cx.simulate_mouse_move(inside, None, gpui::Modifiers::default());
    cx.run_until_parked();
    let plus = gpui::point(
        paragraph.left() - gpui::px(4. + 16. + 2. + 8.),
        paragraph.top() + paragraph.size.height.min(gpui::px(22.)) / 2.,
    );
    cx.simulate_mouse_move(plus, None, gpui::Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(plus, gpui::Modifiers::default());
    cx.run_until_parked();
    let text = cx.update(|_, cx| editor.read(cx).input.read(cx).text().to_string());
    assert_eq!(
        text,
        TEXT.replace(
            "A paragraph under the title.\n",
            "A paragraph under the title.\n\n/\n"
        ),
        "a click on the plus adds a line holding a slash below the paragraph"
    );
    let caret = cx.update(|_, cx| editor.read(cx).input.read(cx).cursor());
    assert_eq!(
        caret,
        TEXT.find("A paragraph under the title.\n")
            .expect("in the note")
            + "A paragraph under the title.\n\n/".len(),
        "the caret follows the slash"
    );
}

#[gpui::test]
fn ctrl_shift_enter_opens_a_slash_line_below_the_block_of_the_caret(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
    });
    let library = library("insert-below", TEXT);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let id = library.note_by_path(Path::new(NOTE)).expect("listed");
        let meta = library.note(id).expect("its metadata");
        let options = EditorOptions {
            view: ViewMode::Live,
            line_numbers: false,
            typesetting: Typesetting::compact(MEASURE),
            autosave: Duration::from_secs(60),
            wrap: true,
            tab_width: 4,
            font: EditorFont::from_choice(0),
            bounds: EditorBounds::default(),
            edit_in_place: true,
        };
        let editor = cx.new(|cx| {
            let mut editor = NoteEditor::new(meta, library.clone(), options, window, cx);
            editor.set_sheet_width(MEASURE + 96., cx);
            editor
        });
        cx.observe(&editor, |_, _, cx| cx.notify()).detach();
        EditorHost { editor }
    });
    let editor = cx.update(|_, cx| host.read(cx).editor.clone());
    cx.update(|window, cx| editor.update(cx, |editor, cx| editor.load(window, cx).detach()));
    cx.run_until_parked();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let reading = cx.update(|_, cx| editor.read(cx).reading.clone());
    let one = cx.update(|_, cx| {
        reading
            .read(cx)
            .script_text_bounds("one")
            .expect("the first entry drawn")
    });
    cx.simulate_click(
        one.origin + gpui::point(gpui::px(4.), gpui::px(4.)),
        gpui::Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(
        cx.update(|_, cx| editor.read(cx).caret_in_place(cx)),
        "a click in the entry puts the caret there"
    );
    let opened = cx.update(|window, cx| {
        reading.update(cx, |reading, cx| {
            reading.insert_below_caret_block(window, cx)
        })
    });
    cx.run_until_parked();
    assert!(opened, "the shortcut opened no slash line");
    let text = cx.update(|_, cx| editor.read(cx).input.read(cx).text().to_string());
    assert_eq!(
        text,
        TEXT.replace("- one\n- two\n", "- one\n\n/\n\n- two\n"),
        "the slash line goes below the entry that holds the caret"
    );
}

fn long_note() -> String {
    let mut text = String::from("# Long\n\n");
    for n in 0..300 {
        text.push_str(&format!("Paragraph {n} with a few words to read.\n\n"));
    }
    text
}

fn reading_window<'a>(
    cx: &'a mut TestAppContext,
    name: &str,
) -> (Entity<ReadingView>, &'a mut gpui::VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
        cx.set_smooth_wheel_scrolling(true);
        cx.set_kinetic_scrolling(true);
    });
    let text = long_note();
    let library = library(name, &text);
    let built = {
        let id = library.note_by_path(Path::new(NOTE)).expect("listed");
        let meta = library.note(id).expect("its metadata");
        Arc::new(focus_view_reading::model::build_text(
            &text,
            Some(&meta),
            library.vault().as_ref(),
            None,
        ))
    };
    let (host, cx) = cx.add_window_view(|_, cx| {
        let reading = cx.new(|cx| {
            let mut reading = ReadingView::new(Typesetting::compact(MEASURE), cx);
            reading.set_sheet_width(Some(MEASURE + 96.), cx);
            reading.set_built(built, cx);
            reading
        });
        Host { reading }
    });
    let reading = cx.update(|_, cx| host.read(cx).reading.clone());
    cx.run_until_parked();
    (reading, cx)
}

fn scrolled(reading: &Entity<ReadingView>, cx: &mut gpui::VisualTestContext) -> f32 {
    cx.update(|_, cx| reading.read(cx).scrolled())
}

fn frames(reading: &Entity<ReadingView>, cx: &mut gpui::VisualTestContext) -> Vec<f32> {
    let mut seen = vec![scrolled(reading, cx)];
    for _ in 0..400 {
        std::thread::sleep(Duration::from_micros(16_667));
        let ran = cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        seen.push(scrolled(reading, cx));
        if ran == 0 {
            break;
        }
    }
    seen
}

fn wheel(lines: f32) -> gpui::ScrollEvent {
    gpui::ScrollEvent {
        position: gpui::point(gpui::px(400.), gpui::px(300.)),
        delta: gpui::ScrollDelta::Lines(gpui::point(0., lines)),
        ..Default::default()
    }
}

fn swipe(pixels: f32, phase: gpui::TouchPhase) -> gpui::ScrollEvent {
    gpui::ScrollEvent {
        position: gpui::point(gpui::px(400.), gpui::px(300.)),
        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(pixels))),
        touch_phase: phase,
        ..Default::default()
    }
}

#[gpui::test]
fn a_wheel_notch_moves_at_once_then_glides_to_where_a_jump_would_land(cx: &mut TestAppContext) {
    let (reading, cx) = reading_window(cx, "wheel");
    cx.update(|_, cx| cx.set_smooth_wheel_scrolling(false));
    cx.simulate_event(wheel(-3.));
    let jump = scrolled(&reading, cx);
    assert!(jump > 40., "a notch without gliding scrolls {jump} px");
    cx.simulate_event(wheel(3.));
    assert_eq!(scrolled(&reading, cx), 0.);

    cx.update(|_, cx| cx.set_smooth_wheel_scrolling(true));
    cx.simulate_event(wheel(-3.));
    let first = scrolled(&reading, cx);
    assert!(
        first > jump * 0.2 && first < jump * 0.5,
        "the notch moves {first} px of {jump} at once"
    );
    let seen = frames(&reading, cx);
    let landed = *seen.last().expect("frames");
    assert!(
        (landed - jump).abs() < 0.5,
        "the glide lands at {landed} px, the jump at {jump} px"
    );
    assert!(
        seen.windows(2).all(|w| w[1] >= w[0]),
        "the glide never goes back: {seen:?}"
    );
    assert!(seen.len() <= 16, "the glide takes {} frames", seen.len());
}

#[gpui::test]
fn a_swipe_released_at_speed_coasts_and_a_touch_stops_it(cx: &mut TestAppContext) {
    let (reading, cx) = reading_window(cx, "swipe");
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(8));
        cx.simulate_event(swipe(-16., gpui::TouchPhase::Moved));
    }
    let lifted = scrolled(&reading, cx);
    assert!(
        (lifted - 160.).abs() < 0.5,
        "the fingers moved the note {lifted} px"
    );
    cx.simulate_event(swipe(0., gpui::TouchPhase::Ended));
    let seen = frames(&reading, cx);
    let coasted = seen.last().expect("frames") - lifted;
    assert!(
        coasted > 200. && coasted < 700.,
        "the note coasted {coasted} px after the lift"
    );
    assert!(seen.windows(2).all(|w| w[1] >= w[0]));

    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(8));
        cx.simulate_event(swipe(-16., gpui::TouchPhase::Moved));
    }
    cx.simulate_event(swipe(0., gpui::TouchPhase::Ended));
    let before = scrolled(&reading, cx);
    for _ in 0..3 {
        std::thread::sleep(Duration::from_micros(16_667));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    let coasting = scrolled(&reading, cx);
    assert!(coasting > before, "the second swipe coasts");
    cx.simulate_event(swipe(0., gpui::TouchPhase::Started));
    let held = scrolled(&reading, cx);
    let seen = frames(&reading, cx);
    assert_eq!(
        *seen.last().expect("frames"),
        held,
        "fingers put back on the pad stop the note"
    );
}
