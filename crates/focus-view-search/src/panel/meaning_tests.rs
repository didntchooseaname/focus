use std::path::Path;

use focus_ai::embed::Purpose;
use focus_core::OpenOptions;
use focus_semantic::{Embed, Failure, SemanticIndex, Status};
use gpui::{TestAppContext, VisualTestContext};

use super::*;

struct Words {
    down: bool,
}

impl Embed for Words {
    fn model(&self) -> &str {
        "words"
    }

    fn embed(
        &self,
        texts: &[String],
        _: Purpose,
        _: &Cancel,
    ) -> Result<Vec<Vec<f32>>, focus_ai::Error> {
        if self.down {
            return Err(focus_ai::Error::Network("connection refused".into()));
        }
        let axis = |text: &str, words: &[&str]| {
            if words.iter().any(|w| text.contains(w)) {
                1.0
            } else {
                0.0
            }
        };
        Ok(texts
            .iter()
            .map(|text| {
                let text = text.to_lowercase();
                vec![
                    axis(&text, &["cat", "feline", "kitten"]),
                    axis(&text, &["tax", "invoice", "budget"]),
                    0.1,
                ]
            })
            .collect())
    }
}

struct Setup<'a> {
    panel: Entity<SearchPanel>,
    index: Arc<SemanticIndex>,
    cx: &'a mut VisualTestContext,
}

fn setup<'a>(cx: &'a mut TestAppContext, name: &str, down: bool) -> Setup<'a> {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
    });
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp/search-meaning")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("vault");
    std::fs::create_dir_all(&notes).expect("a vault under target/");
    std::fs::write(notes.join("Pets.md"), "# Pets\n\nMy cat sleeps all day.\n").expect("a note");
    std::fs::write(notes.join("Taxes.md"), "# Taxes\n\nSend the invoice.\n").expect("a note");
    let vault = Vault::open(
        &notes,
        OpenOptions {
            cache_dir: root.join("cache"),
            ignore: Vec::new(),
            watch: false,
        },
    )
    .expect("the vault opened");
    let index = SearchIndex::open(vault.clone(), &root.join("cache"), &|_| {}).expect("an index");
    let meaning =
        SemanticIndex::start(vault.clone(), &root.join("cache"), Arc::new(Words { down }))
            .expect("the meaning index started");
    let until = Instant::now() + Duration::from_secs(20);
    while matches!(meaning.status(), Status::Loading | Status::Indexing { .. }) {
        assert!(Instant::now() < until, "{:?}", meaning.status());
        std::thread::sleep(Duration::from_millis(10));
    }
    let services = SearchServices {
        vault,
        index,
        assist: None,
        redaction: redact::Options {
            secrets: true,
            ip_addresses: false,
            hostnames: false,
        },
    };
    let (panel, cx) = cx.add_window_view(SearchPanel::new);
    panel.update_in(cx, |panel, window, cx| {
        panel.set_services(Some(services), window, cx)
    });
    cx.run_until_parked();
    Setup {
        panel,
        index: meaning,
        cx,
    }
}

fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(400));
    cx.run_until_parked();
}

fn shown(panel: &Entity<SearchPanel>, cx: &mut VisualTestContext) -> Option<meaning_ui::Shown> {
    cx.update(|_, cx| panel.read(cx).meaning_shown(cx))
}

fn titles(panel: &Entity<SearchPanel>, cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|_, cx| {
        panel
            .read(cx)
            .rows
            .iter()
            .filter_map(|row| match row {
                Row::Header { title, .. } => Some(title.to_string()),
                _ => None,
            })
            .collect()
    })
}

#[gpui::test]
fn a_description_finds_the_note_that_means_it(cx: &mut TestAppContext) {
    let Setup { panel, index, cx } = setup(cx, "found", false);
    panel.update_in(cx, |panel, window, cx| {
        panel.set_meaning(
            Meaning::On(index),
            "http://127.0.0.1:11434/v1".into(),
            window,
            cx,
        );
        panel.set_meaning_active(true, window, cx);
    });
    settle(cx);
    assert_eq!(shown(&panel, cx), Some(meaning_ui::Shown::Describe));
    panel.update_in(cx, |panel, window, cx| {
        panel.set_query("a feline that naps", window, cx)
    });
    settle(cx);
    assert_eq!(shown(&panel, cx), Some(meaning_ui::Shown::Rows));
    assert_eq!(titles(&panel, cx)[0], "Pets");
    let first_line = cx.update(|_, cx| panel.read(cx).rows.get(1).cloned());
    assert!(
        matches!(
            &first_line,
            Some(Row::Line { line: 0, text, .. }) if text.contains("My cat sleeps")
        ),
        "{first_line:?}"
    );
    assert!(cx.update(|_, cx| !panel.read(cx).is_busy()));
}

#[gpui::test]
fn the_off_state_is_shown_and_alt_m_or_replace_goes_back_to_words(cx: &mut TestAppContext) {
    let Setup { panel, cx, .. } = setup(cx, "off", false);
    panel.update_in(cx, |panel, window, cx| {
        panel.set_query("Send", window, cx);
        panel.focus_field(window, cx);
    });
    cx.simulate_keystrokes("alt-m");
    settle(cx);
    assert!(cx.update(|_, cx| panel.read(cx).meaning_active()));
    assert_eq!(shown(&panel, cx), Some(meaning_ui::Shown::Off));
    assert!(titles(&panel, cx).is_empty());
    panel.update_in(cx, |panel, window, cx| {
        panel.set_meaning(Meaning::AiOff, String::new(), window, cx)
    });
    assert_eq!(shown(&panel, cx), Some(meaning_ui::Shown::AiOff));
    panel.update_in(cx, |panel, window, cx| {
        panel.set_meaning(Meaning::NotLocal, "http://10.0.0.2/v1".into(), window, cx)
    });
    assert_eq!(shown(&panel, cx), Some(meaning_ui::Shown::NotLocal));
    panel.update_in(cx, |panel, window, cx| {
        panel.set_replace_open(true, window, cx)
    });
    assert!(cx.update(|_, cx| !panel.read(cx).meaning_active()));
    panel.update_in(cx, |panel, window, cx| {
        panel.set_replace_open(false, window, cx);
        panel.set_meaning_active(true, window, cx);
    });
    cx.simulate_keystrokes("alt-m");
    settle(cx);
    assert!(cx.update(|_, cx| !panel.read(cx).meaning_active()));
    assert_eq!(shown(&panel, cx), None);
    assert_eq!(titles(&panel, cx), ["Taxes"], "the word search is back");
}

#[gpui::test]
fn a_server_that_does_not_answer_is_reported(cx: &mut TestAppContext) {
    let Setup { panel, index, cx } = setup(cx, "down", true);
    assert_eq!(index.status(), Status::Failed(Failure::Unreachable));
    panel.update_in(cx, |panel, window, cx| {
        panel.set_meaning(
            Meaning::On(index),
            "http://127.0.0.1:9/v1".into(),
            window,
            cx,
        );
        panel.set_meaning_active(true, window, cx);
        panel.set_query("cat", window, cx);
    });
    settle(cx);
    cx.update(|_, cx| {
        let panel = panel.read(cx);
        assert_eq!(panel.meaning.failure, Some(Failure::Unreachable));
        assert_eq!(
            panel.meaning.status,
            Some(Status::Failed(Failure::Unreachable))
        );
        assert!(panel.rows.is_empty());
    });
}
