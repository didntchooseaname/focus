use std::path::Path;
use std::sync::Arc;

use focus_view_reading::ReadingView;
use focus_view_reading::view::Typesetting;
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div,
};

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
