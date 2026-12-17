use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use focus_view_reading::view::Typesetting;
use gpui::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _,
    TestAppContext, Window, div,
};

use crate::editing::{EditorBounds, EditorFont};
use crate::editor::{EditorOptions, NoteEditor, ViewMode};
use crate::library::Library;

const NOTE: &str = "F-001-Weak password.md";
const TEXT: &str = "---\nid: F-001\ntitle: Weak password\n---\n# Weak password\n\n## Description\n\nThe admin page takes admin:admin.\n\n## Evidence\n\nLogin request below.\n\n```http\nPOST /login HTTP/1.1\n## not a heading\n```\n\n## Impact\n\nFull control.\n";

struct Host {
    editor: Entity<NoteEditor>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(self.editor.read(cx).reading.clone())
    }
}

fn library(name: &str) -> Arc<Library> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../target/test-tmp/evidence-editor")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("vault");
    std::fs::create_dir_all(&notes).expect("a vault under target/");
    std::fs::write(notes.join(NOTE), TEXT).expect("the note written");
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

fn open<'a>(
    view: ViewMode,
    name: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<NoteEditor>, &'a mut gpui::VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
    });
    let library = library(name);
    let (host, cx) = cx.add_window_view(|window, cx| {
        let id = library.note_by_path(Path::new(NOTE)).expect("listed");
        let meta = library.note(id).expect("its metadata");
        let options = EditorOptions {
            view,
            line_numbers: false,
            typesetting: Typesetting::compact(640.),
            autosave: Duration::from_secs(60),
            wrap: true,
            tab_width: 4,
            font: EditorFont::from_choice(0),
            bounds: EditorBounds::default(),
            edit_in_place: true,
        };
        let editor = cx.new(|cx| NoteEditor::new(meta, library.clone(), options, window, cx));
        Host { editor }
    });
    let editor = cx.update(|_, cx| host.read(cx).editor.clone());
    cx.update(|window, cx| editor.update(cx, |editor, cx| editor.load(window, cx).detach()));
    cx.run_until_parked();
    (editor, cx)
}

fn text(editor: &Entity<NoteEditor>, cx: &mut gpui::VisualTestContext) -> String {
    cx.update(|_, cx| editor.read(cx).input.read(cx).text().to_string())
}

#[gpui::test]
fn a_picture_dropped_on_a_finding_in_reading_lands_in_its_evidence(cx: &mut TestAppContext) {
    let (editor, cx) = open(ViewMode::Reading, "reading", cx);
    let inserted = cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.insert_in_section("Evidence", "![[2026-12-17-101500-01.png]]", window, cx)
        })
    });
    assert!(inserted);
    assert_eq!(
        text(&editor, cx),
        TEXT.replace(
            "## not a heading\n```\n\n## Impact",
            "## not a heading\n```\n\n![[2026-12-17-101500-01.png]]\n\n## Impact"
        )
    );
}

#[gpui::test]
fn live_view_without_a_caret_uses_the_evidence_section_too(cx: &mut TestAppContext) {
    let (editor, cx) = open(ViewMode::Live, "live", cx);
    let inserted = cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.insert_in_section("Evidence", "![[shot.png]]", window, cx)
        })
    });
    assert!(inserted);
    let after = text(&editor, cx);
    assert!(
        after.contains("```\n\n![[shot.png]]\n\n## Impact"),
        "{after}"
    );
    let missing = cx.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.insert_in_section("Proof of concept", "![[x.png]]", window, cx)
        })
    });
    assert!(
        !missing,
        "without the section the caller appends at the end"
    );
    assert_eq!(text(&editor, cx), after);
}
