//! When a note is read again while it is typed in.

use super::*;
use crate::editor::{REPARSE, REPARSE_AT_MOST};

const BETWEEN_KEYS: Duration = Duration::from_millis(100);

impl Bench {
    fn wait(&mut self, time: Duration) {
        self.cx.executor().advance_clock(time);
        self.cx.run_until_parked();
    }

    /// The lines of each block as drawn, and as the whole text gives them.
    fn blocks(&mut self) -> (Vec<u32>, Vec<u32>) {
        self.update(|shell, _, cx| {
            let editor = shell.active_editor().expect("a note open").read(cx);
            let starts = |built: &focus_view_reading::Built| {
                built.items.iter().map(|item| item.lines.start).collect()
            };
            let drawn = editor.reading.read(cx);
            let drawn = starts(drawn.built().expect("a note read"));
            let text = editor.input.read(cx).text().to_string();
            let resolver = editor.resolver();
            let whole = focus_view_reading::model::build_text(&text, None, resolver.as_ref(), None);
            (drawn, starts(&whole))
        })
    }

    fn typing_at(&mut self, text: &str) {
        let at = self.point_of(text);
        self.cx.simulate_click(at, Modifiers::default());
        self.key("home");
        // The first key after a note opens always has it read again.
        self.cx.simulate_input("x");
        self.key("backspace");
        self.settle();
        self.wait(REPARSE);
        self.settle();
    }
}

#[test]
fn a_note_is_read_again_once_typing_pauses() {
    let mut bench = Bench::new("pause");
    bench.open(SHORT, ViewMode::Live);
    bench.typing_at("Paragraph 2:");
    let (before, whole) = bench.blocks();
    assert_eq!(before, whole);

    bench.cx.simulate_input("~~~");
    assert!(
        bench.update(|shell, _, cx| {
            let editor = shell.active_editor().expect("a note open").read(cx);
            editor
                .reading
                .read(cx)
                .script_text_bounds("the quick brown")
                .is_some()
        }),
        "the line typed in is drawn at once"
    );
    let (drawn, whole) = bench.blocks();
    assert_ne!(whole, before, "a fence takes the lines below it");
    assert_ne!(drawn, whole, "they are read once the typing pauses");
    bench.wait(REPARSE - Duration::from_millis(1));
    assert_ne!(bench.blocks().0, whole);
    bench.wait(Duration::from_millis(2));
    assert_eq!(bench.blocks().0, whole);

    bench.update(|shell, window, cx| {
        let editor = shell.active_editor().expect("a note open").clone();
        editor.update(cx, |editor, cx| {
            let text = editor.input.read(cx).text().to_string();
            let fence = text.find("~~~").expect("the fence");
            editor.replace_range(fence..fence + 3, "", fence, window, cx);
        });
    });
    bench.wait(REPARSE);
    assert_eq!(bench.blocks(), (before.clone(), before));
}

#[test]
fn a_note_is_read_again_during_a_long_typing() {
    let mut bench = Bench::new("typing");
    bench.open(SHORT, ViewMode::Live);
    bench.typing_at("Paragraph 2:");
    bench.cx.simulate_input("~~~");
    let mut waited = Duration::ZERO;
    while waited < REPARSE_AT_MOST - BETWEEN_KEYS {
        bench.wait(BETWEEN_KEYS);
        waited += BETWEEN_KEYS;
        let (drawn, whole) = bench.blocks();
        assert_ne!(drawn, whole, "after {waited:?}");
        bench.cx.simulate_input("x");
    }
    bench.wait(BETWEEN_KEYS);
    let (drawn, whole) = bench.blocks();
    assert_eq!(drawn, whole);
}

#[test]
fn only_the_source_view_keeps_a_parser() {
    let mut bench = Bench::new("parser");
    let mut parsed = |bench: &mut Bench, view| {
        bench.open(SHORT, view);
        bench.settle();
        bench.update(|shell, _, cx| {
            let editor = shell.active_editor().expect("a note open").read(cx);
            editor.input.read(cx).has_parser()
        })
    };
    assert!(!parsed(&mut bench, ViewMode::Live));
    assert!(parsed(&mut bench, ViewMode::Source));
    assert!(!parsed(&mut bench, ViewMode::Live));
    bench.key("a");
    bench.settle();
    assert!(!parsed(&mut bench, ViewMode::Live));

    assert!(parsed(&mut bench, ViewMode::Source));
    bench.open(LONG, ViewMode::Live);
    bench.open(SHORT, ViewMode::Live);
    assert!(
        !parsed(&mut bench, ViewMode::Live),
        "nor once its tab is back"
    );
}
