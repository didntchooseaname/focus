use std::sync::Mutex;

use focus_ai::agent::{self, ToolHost, ToolOutcome};
use focus_ai::{
    ApiKey, Cancel, ChatRequest, Client, Config, Error, Message, Provider, Role, StreamEvent,
    ToolCall, ToolSpec, Usage,
};

fn deepseek_key() -> ApiKey {
    focus_ai::keystore::load()
        .map(|(key, _)| key)
        .expect("no DeepSeek key: set DEEPSEEK_API_KEY or store one in Focus")
}

fn deepseek(thinking: bool, max_tokens: u32) -> Client {
    let mut config = Config::new(deepseek_key());
    config.effort = if thinking {
        focus_ai::Effort::High
    } else {
        focus_ai::Effort::Off
    };
    config.max_tokens = Some(max_tokens);
    Client::new(config)
}

fn said(role: Role, content: &str) -> Message {
    Message {
        role,
        content: content.into(),
        reasoning: None,
        tool_calls: Vec::new(),
        tool_call_id: None,
    }
}

#[derive(Default, Debug)]
struct Seen {
    usage: Option<Usage>,
    finish: Option<String>,
    reasoning_events: usize,
}

fn ask(client: &Client, messages: Vec<Message>, tools: Vec<ToolSpec>) -> (Message, Seen) {
    let mut seen = Seen::default();
    let request = ChatRequest {
        messages,
        tools,
        json: false,
    };
    let message = client
        .chat_stream(&request, &Cancel::new(), &mut |event| match event {
            StreamEvent::Usage(usage) => seen.usage = Some(usage),
            StreamEvent::Done { finish_reason } => seen.finish = Some(finish_reason),
            StreamEvent::Reasoning(_) => seen.reasoning_events += 1,
            _ => {}
        })
        .unwrap_or_else(|error| panic!("request failed: {error}"));
    eprintln!("{seen:?} content={:?}", message.content);
    (message, seen)
}

struct SecretNumber {
    calls: Mutex<u32>,
}

impl ToolHost for SecretNumber {
    fn specs(&self) -> Vec<ToolSpec> {
        vec![ToolSpec {
            name: "get_secret_number".into(),
            description: "Return the secret number of the day.".into(),
            parameters: serde_json::json!({ "type": "object", "properties": {}, "required": [] }),
        }]
    }

    fn call(&self, _: &ToolCall, _: &Cancel) -> ToolOutcome {
        *self.calls.lock().unwrap() += 1;
        ToolOutcome::Ok("42".into())
    }
}

fn tool_turn(client: &Client) -> Vec<Message> {
    let host = SecretNumber {
        calls: Mutex::new(0),
    };
    let mut messages = vec![said(
        Role::User,
        "Call get_secret_number once, then reply with the number it returns and nothing else.",
    )];
    let usage = agent::run(client, &mut messages, &host, 3, &Cancel::new(), &mut |_| {})
        .unwrap_or_else(|error| panic!("tool loop failed: {error}"));
    eprintln!("tool turn usage: {usage:?}");
    assert_eq!(*host.calls.lock().unwrap(), 1);
    assert!(messages.last().unwrap().content.contains("42"));
    messages
}

#[test]
#[ignore = "sends small requests to api.deepseek.com with the key Focus would use"]
fn deepseek_flash_streams_a_plain_answer_with_thinking_off() {
    let (message, seen) = ask(
        &deepseek(false, 200),
        vec![said(Role::User, "Reply with the single word pong.")],
        Vec::new(),
    );
    assert!(message.content.to_lowercase().contains("pong"));
    assert!(message.reasoning.is_none() && seen.reasoning_events == 0);
    assert_eq!(seen.finish.as_deref(), Some("stop"));
    let usage = seen.usage.expect("usage");
    assert!(usage.prompt_tokens > 0 && usage.completion_tokens > 0);
    assert_eq!(usage.reasoning_tokens, 0);
    assert_eq!(
        usage.cache_hit_tokens + usage.cache_miss_tokens,
        usage.prompt_tokens
    );
}

#[test]
#[ignore = "sends small requests to api.deepseek.com with the key Focus would use"]
fn deepseek_flash_thinks_with_thinking_on_and_counts_its_reasoning_tokens() {
    let (message, seen) = ask(
        &deepseek(true, 1500),
        vec![said(
            Role::User,
            "What is 17 times 23? Answer with the number only.",
        )],
        Vec::new(),
    );
    assert!(message.content.contains("391"), "{}", message.content);
    assert!(message.reasoning.is_some_and(|r| !r.is_empty()));
    assert!(seen.reasoning_events > 0);
    let usage = seen.usage.expect("usage");
    assert!(usage.reasoning_tokens > 0 && usage.reasoning_tokens < usage.completion_tokens);
}

#[test]
#[ignore = "sends small requests to api.deepseek.com with the key Focus would use"]
fn a_thinking_tool_turn_returns_its_reasoning_and_a_later_turn_without_tools_still_works() {
    let client = deepseek(true, 1500);
    let mut messages = tool_turn(&client);
    let calling = messages
        .iter()
        .find(|m| !m.tool_calls.is_empty())
        .expect("a tool call");
    assert!(calling.reasoning.as_deref().is_some_and(|r| !r.is_empty()));
    messages.push(said(
        Role::User,
        "Add one to that number. Reply with the result only.",
    ));
    let (message, _) = ask(&client, messages, Vec::new());
    assert!(message.content.contains("43"), "{}", message.content);
}

#[test]
#[ignore = "sends small requests to api.deepseek.com with the key Focus would use"]
fn the_api_refuses_a_thinking_tool_turn_whose_reasoning_is_left_out() {
    let client = deepseek(true, 1500);
    let mut messages = tool_turn(&client);
    for message in &mut messages {
        message.reasoning = None;
    }
    messages.push(said(Role::User, "Thanks."));
    let request = ChatRequest {
        messages,
        tools: SecretNumber {
            calls: Mutex::new(0),
        }
        .specs(),
        json: false,
    };
    let outcome = client.chat_stream(&request, &Cancel::new(), &mut |_| {});
    eprintln!("without reasoning_content: {outcome:?}");
    assert!(
        matches!(outcome, Err(Error::BadRequest { status: 400, .. })),
        "{outcome:?}"
    );
}

#[test]
#[ignore = "sends small requests to api.deepseek.com with the key Focus would use"]
fn the_deepseek_model_list_and_balance_are_read() {
    let client = deepseek(false, 200);
    let models: Vec<String> = client
        .models()
        .expect("model list")
        .into_iter()
        .map(|m| m.id)
        .collect();
    eprintln!("models: {models:?}");
    assert!(models.iter().any(|m| m == focus_ai::MODEL_FLASH));
    let balance = client.balance().expect("balance");
    let currencies: Vec<&str> = balance.balances.iter().map(|(c, _)| c.as_str()).collect();
    eprintln!(
        "available: {}, currencies: {currencies:?}",
        balance.available
    );
}

fn opencode(provider: Provider) -> Client {
    let key = focus_ai::keystore::provider_key::load(provider)
        .expect("no OpenCode key: set OPENCODE_API_KEY or store one in Focus");
    let mut config = Config::for_provider(provider, key);
    config.max_tokens = Some(1500);
    Client::new(config)
}

#[test]
#[ignore = "sends small requests to opencode.ai with the key Focus would use"]
fn both_opencode_offers_list_their_default_model_and_run_a_tool_turn() {
    for provider in [Provider::OpenCode, Provider::OpenCodeGo] {
        let client = opencode(provider);
        let models: Vec<String> = client
            .models()
            .expect("model list")
            .into_iter()
            .map(|m| m.id)
            .collect();
        eprintln!("{}: {models:?}", provider.spec().label);
        assert!(
            models
                .iter()
                .any(|m| Some(m.as_str()) == provider.default_model())
        );
        let (message, seen) = ask(
            &client,
            vec![said(Role::User, "Reply with the single word pong.")],
            Vec::new(),
        );
        assert!(message.content.to_lowercase().contains("pong"));
        assert!(seen.usage.is_some_and(|u| u.completion_tokens > 0));
        tool_turn(&client);
    }
}
