use std::path::Path;

use focus_core::OpenOptions;
use focus_mcp::VaultTools;
use gpui::{TestAppContext, VisualTestContext};

use super::*;
use crate::fake::FakeBackend;
use crate::model::{Assistant, Part, UserTurn};

struct NoEditor;

impl EditorContext for NoEditor {
    fn snapshot(&self, _: &App) -> Snapshot {
        Snapshot::default()
    }
}

fn panel_window<'a>(
    name: &str,
    cx: &'a mut TestAppContext,
) -> (Entity<AiPanel>, &'a mut VisualTestContext) {
    cx.update(|cx| {
        gpui_component::init(cx);
        focus_kit::init(focus_kit::Mode::Dark, cx).expect("the interface initialized");
        cx.set_smooth_wheel_scrolling(false);
        cx.set_kinetic_scrolling(false);
    });
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-tmp")
        .join(name);
    let _ = std::fs::remove_dir_all(&root);
    let notes = root.join("vault");
    std::fs::create_dir_all(&notes).expect("a vault under target/");
    std::fs::write(notes.join("Welcome.md"), "# Welcome\n").expect("a note");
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
    let gate = WriteGate::new();
    let services = Services {
        vault: vault.clone(),
        index: index.clone(),
        editor: std::rc::Rc::new(NoEditor),
        tools: Arc::new(VaultTools::new(vault, index)),
        gate,
        history_dir: None,
    };
    let backend: Arc<dyn ChatBackend> = Arc::new(FakeBackend::new(Vec::new(), Duration::ZERO));
    let settings = AiSettings {
        provider: Some(focus_ai::Provider::DeepSeek),
        enabled: true,
        reduce_motion: true,
        ..AiSettings::default()
    };
    let (panel, cx) = cx
        .add_window_view(|window, cx| AiPanel::new(services, Some(backend), settings, window, cx));
    cx.run_until_parked();
    (panel, cx)
}

fn stream(panel: &Entity<AiPanel>, chunk: String, cx: &mut VisualTestContext) {
    panel.update(cx, |panel, cx| {
        panel.apply(
            Msg::Event(AgentEvent::Stream(StreamEvent::Content(chunk))),
            cx,
        );
        panel.reparse_live(true, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

fn position(panel: &Entity<AiPanel>, cx: &mut VisualTestContext) -> (f32, f32) {
    cx.update(|_, cx| {
        let list = &panel.read(cx).list;
        (
            -f32::from(list.scroll_px_offset_for_scrollbar().y),
            f32::from(list.max_offset_for_scrollbar().y),
        )
    })
}

fn chunk(i: usize) -> String {
    format!(
        "Line {i} of a long answer, written long enough to wrap in the panel like a real one.\n\n"
    )
}

#[gpui::test]
fn a_streamed_answer_keeps_its_end_in_view_and_the_wheel_scrolls_it_back(cx: &mut TestAppContext) {
    let (panel, cx) = panel_window("ai-scroll", cx);
    panel.update(cx, |panel, cx| {
        panel.entries.push(Entry::User(UserTurn {
            text: "Explain the note".into(),
            chips: Vec::new(),
            masked: 0,
            wire_start: 0,
            prompt: "Explain the note".into(),
            action: None,
        }));
        panel.entries.push(Entry::Assistant(Assistant::new()));
        panel.follow_tail();
        cx.notify();
    });
    cx.run_until_parked();

    let mut overflowed = 0;
    for i in 0..80 {
        stream(&panel, chunk(i), cx);
        let (offset, max) = position(&panel, cx);
        if max > 0. {
            overflowed += 1;
            assert!(
                max - offset <= 1.,
                "chunk {i}: the view sits at {offset} px of {max} px instead of the end"
            );
        }
    }
    assert!(
        overflowed > 20,
        "the answer outgrew the panel only {overflowed} times"
    );

    let (_, max) = position(&panel, cx);
    let bounds = cx.update(|_, cx| panel.read(cx).list.viewport_bounds());
    cx.simulate_event(gpui::ScrollEvent {
        position: bounds.center(),
        delta: gpui::ScrollDelta::Lines(gpui::point(0., 3.)),
        ..Default::default()
    });
    cx.run_until_parked();
    let (read_at, _) = position(&panel, cx);
    assert!(
        read_at < max - 10.,
        "the wheel moved the view to {read_at} px of {max} px"
    );
    assert!(
        !cx.update(|_, cx| panel.read(cx).follow),
        "the panel still follows"
    );
    let below = cx.update(|_, cx| panel.read(cx).lines_below());
    let expected = ((max - read_at) / 20.).ceil() as usize;
    assert_eq!(below, expected, "lines left below the view");
    assert!(below > 0);

    for i in 80..90 {
        stream(&panel, chunk(i), cx);
    }
    let (still, grown) = position(&panel, cx);
    assert!(grown > max, "the answer kept growing");
    assert!(
        (still - read_at).abs() <= 1.,
        "the text read moved from {read_at} px to {still} px while the answer grew"
    );
    assert!(
        cx.update(|_, cx| panel.read(cx).new_below),
        "no mark for the text below"
    );

    panel.update(cx, |panel, cx| panel.scroll_to_bottom(cx));
    cx.run_until_parked();
    stream(&panel, chunk(90), cx);
    let (offset, max) = position(&panel, cx);
    assert!(
        max - offset <= 1.,
        "back at {offset} px of {max} px after the button"
    );
    assert_eq!(cx.update(|_, cx| panel.read(cx).lines_below()), 0);
}

fn user_turn(text: &str) -> Entry {
    Entry::User(UserTurn {
        text: text.into(),
        chips: Vec::new(),
        masked: 0,
        wire_start: 0,
        prompt: text.into(),
        action: None,
    })
}

#[gpui::test]
fn continue_is_offered_only_after_a_finished_answer_stopped_by_the_step_limit(
    cx: &mut TestAppContext,
) {
    let (panel, cx) = panel_window("ai-continue", cx);
    let offered = |panel: &Entity<AiPanel>, cx: &mut VisualTestContext| {
        cx.update(|_, cx| panel.read(cx).can_continue())
    };
    assert!(!offered(&panel, cx), "offered in an empty conversation");
    panel.update(cx, |panel, _| {
        panel.entries.push(user_turn("Find the broken links"));
        let mut answer = Assistant::new();
        answer.parts.push(Part::Notice(STEP_LIMIT));
        panel.entries.push(Entry::Assistant(answer));
    });
    assert!(!offered(&panel, cx), "offered while the answer streams");
    panel.update(cx, |panel, _| {
        if let Some(Entry::Assistant(answer)) = panel.entries.last_mut() {
            answer.live = false;
        }
    });
    assert!(offered(&panel, cx), "not offered after the step limit");
    panel.update(cx, |panel, _| {
        panel.entries.push(user_turn("Thanks"));
        let mut answer = Assistant::new();
        answer.live = false;
        panel.entries.push(Entry::Assistant(answer));
    });
    assert!(!offered(&panel, cx), "offered for an answer that finished");
    panel.update(cx, |panel, cx| {
        panel.entries.truncate(2);
        let mut settings = panel.settings.clone();
        settings.enabled = false;
        panel.set_settings(settings, cx);
    });
    assert!(!offered(&panel, cx), "offered with the AI turned off");
}

fn model_server() -> (String, std::thread::JoinHandle<String>) {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
    let address = format!("http://{}/v1", listener.local_addr().expect("its address"));
    let served = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the test connects");
        let mut request = [0u8; 4096];
        let read = stream.read(&mut request).expect("the request");
        let body = r#"{"object":"list","data":[{"id":"qwen3:8b"},{"id":"llama3"}]}"#;
        let answer = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(answer.as_bytes()).expect("the answer");
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    (address, served)
}

#[gpui::test]
fn the_setup_guide_tests_a_local_server_and_hands_over_the_choice(cx: &mut TestAppContext) {
    use crate::setup::Step;
    let (panel, cx) = panel_window("ai-setup", cx);
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let seen = events.clone();
    cx.update(|_, cx| {
        cx.subscribe(&panel, move |_, event: &AiEvent, _| {
            seen.borrow_mut().push(event.clone())
        })
        .detach()
    });
    panel.update(cx, |panel, cx| panel.set_backend(None, cx));
    let (address, served) = model_server();
    panel.update_in(cx, |panel, window, cx| {
        panel.start_setup(window, cx);
        panel.setup_pick(focus_ai::Provider::Ollama, window, cx);
        let field = panel.setup.as_ref().expect("the guide").address.clone();
        field.update(cx, |input, cx| {
            focus_kit::field::set_field_value(input, address.clone(), window, cx)
        });
        panel.setup_test(cx);
    });
    cx.run_until_parked();
    let request = served.join().expect("the server ran");
    assert!(request.starts_with("GET /v1/models "), "{request}");
    cx.update(|_, cx| {
        let setup = panel.read(cx).setup.as_ref().expect("the guide stays open");
        assert_eq!(setup.step, Step::Model);
        assert_eq!(setup.models, ["qwen3:8b", "llama3"]);
        assert_eq!(setup.model.as_deref(), Some("qwen3:8b"));
    });
    panel.update(cx, |panel, cx| {
        panel.setup_choose("llama3".into(), cx);
        panel.setup_finish(cx);
    });
    cx.run_until_parked();
    assert!(cx.update(|_, cx| panel.read(cx).setup.is_none()));
    assert_eq!(
        *events.borrow(),
        [AiEvent::SetupDone {
            provider: focus_ai::Provider::Ollama,
            model: "llama3".into(),
            base_url: Some(address),
        }]
    );
}
