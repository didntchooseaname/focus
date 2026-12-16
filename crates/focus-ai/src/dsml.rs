use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};

use regex::Regex;
use serde_json::{Map, Value};

use crate::ToolCall;

const MARKS: [&str; 2] = ["<｜DSML｜", "<|DSML|"];

static START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<(?:｜|\|)DSML(?:｜|\|)").expect("valid pattern"));
static END: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"</(?:｜|\|)DSML(?:｜|\|)\s*(?:function_calls|tool_calls|calls)\s*>")
        .expect("valid pattern")
});
static INVOKE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<(?:｜|\|)DSML(?:｜|\|)\s*invoke\s+name="([^"]*)"\s*>(.*?)</(?:｜|\|)DSML(?:｜|\|)\s*invoke\s*>"#,
    )
    .expect("valid pattern")
});
static PARAMETER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?s)<(?:｜|\|)DSML(?:｜|\|)\s*parameter\s+name="([^"]*)"(?:\s+string="(true|false)")?\s*>(.*?)</(?:｜|\|)DSML(?:｜|\|)\s*parameter\s*>"#,
    )
    .expect("valid pattern")
});

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Default)]
pub struct Split {
    pub text: String,
    pub calls: Vec<ToolCall>,
}

pub fn split(content: &str) -> Option<Split> {
    let start = START.find(content)?.start();
    let block = &content[start..];
    let (calls_text, after) = match END.find_iter(block).last() {
        Some(end) => (&block[..end.end()], &block[end.end()..]),
        None => (block, ""),
    };
    let before = content[..start].trim_end();
    let after = after.trim_start();
    let text = match (before.is_empty(), after.is_empty()) {
        (_, true) => before.to_string(),
        (true, false) => after.to_string(),
        (false, false) => format!("{before}\n\n{after}"),
    };
    let calls = INVOKE
        .captures_iter(calls_text)
        .map(|invoke| {
            let mut arguments = Map::new();
            for parameter in PARAMETER.captures_iter(&invoke[2]) {
                arguments.insert(
                    parameter[1].to_string(),
                    value(&parameter[3], parameter.get(2).map(|m| m.as_str())),
                );
            }
            ToolCall {
                id: format!("dsml_{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)),
                name: invoke[1].trim().to_string(),
                arguments: Value::Object(arguments).to_string(),
            }
        })
        .collect();
    Some(Split { text, calls })
}

fn value(raw: &str, string: Option<&str>) -> Value {
    if string == Some("true") {
        return Value::String(raw.to_string());
    }
    serde_json::from_str(raw.trim()).unwrap_or_else(|_| Value::String(raw.to_string()))
}

#[derive(Default)]
pub struct Gate {
    held: String,
    inside: bool,
}

impl Gate {
    pub fn push(&mut self, chunk: &str) -> String {
        self.held.push_str(chunk);
        if self.inside {
            return String::new();
        }
        let keep = match START.find(&self.held) {
            Some(found) => {
                self.inside = true;
                found.start()
            }
            None => partial_mark(&self.held),
        };
        let shown = self.held[..keep].to_string();
        self.held.drain(..keep);
        shown
    }

    pub fn finish(&mut self) -> String {
        let held = std::mem::take(&mut self.held);
        if !std::mem::take(&mut self.inside) {
            return held;
        }
        split(&held).map(|split| split.text).unwrap_or_default()
    }
}

fn partial_mark(text: &str) -> usize {
    match text.rfind('<') {
        Some(at) if MARKS.iter().any(|mark| mark.starts_with(&text[at..])) => at,
        _ => text.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALLS: &str = "\n\n<｜DSML｜ calls>\n<｜DSML｜ invoke name=\"list_folder\">\n<｜DSML｜ parameter name=\"path\" string=\"true\">50_Library/Wikis/HackTricksCloud/banners</｜DSML｜ parameter>\n</｜DSML｜ invoke>\n<｜DSML｜ invoke name=\"search_notes\">\n<｜DSML｜ parameter name=\"query\" string=\"true\">index.html</｜DSML｜ parameter>\n<｜DSML｜ parameter name=\"limit\" string=\"false\">5</｜DSML｜ parameter>\n</｜DSML｜ invoke>\n</｜DSML｜ calls>";

    fn arguments(call: &ToolCall) -> Value {
        serde_json::from_str(&call.arguments).unwrap()
    }

    #[test]
    fn calls_written_as_text_become_tool_calls() {
        let split = split(CALLS).unwrap();
        assert_eq!(split.text, "");
        let names: Vec<&str> = split.calls.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["list_folder", "search_notes"]);
        assert_eq!(
            arguments(&split.calls[0]),
            serde_json::json!({ "path": "50_Library/Wikis/HackTricksCloud/banners" })
        );
        assert_eq!(
            arguments(&split.calls[1]),
            serde_json::json!({ "query": "index.html", "limit": 5 })
        );
        assert_ne!(split.calls[0].id, split.calls[1].id);
    }

    #[test]
    fn the_text_around_the_calls_is_kept_and_other_spellings_are_read() {
        let content = "Let me check.\n<|DSML|function_calls>\n<|DSML|invoke name=\"read_note\">\n<|DSML|parameter name=\"path\">\"a.md\"</|DSML|parameter>\n<|DSML|parameter name=\"lines\">{\"from\": 1}</|DSML|parameter>\n</|DSML|invoke>\n</|DSML|function_calls>\nDone.";
        let split = split(content).unwrap();
        assert_eq!(split.text, "Let me check.\n\nDone.");
        assert_eq!(
            arguments(&split.calls[0]),
            serde_json::json!({ "path": "a.md", "lines": { "from": 1 } })
        );
        assert!(super::split("No calls here, only <b>html</b> and a | bar.").is_none());
    }

    #[test]
    fn a_cut_block_still_gives_its_complete_calls() {
        let cut = &CALLS[..CALLS
            .find("<｜DSML｜ invoke name=\"search_notes\"")
            .unwrap()
            + 20];
        let split = split(cut).unwrap();
        assert_eq!(split.calls.len(), 1);
        assert_eq!(split.calls[0].name, "list_folder");
    }

    #[test]
    fn the_gate_never_shows_calls_whatever_the_chunks() {
        let text = format!("The answer is below.{CALLS}\nAfter.");
        for size in [1, 2, 3, 5, 7, 64] {
            let mut gate = Gate::default();
            let mut shown = String::new();
            let chars: Vec<char> = text.chars().collect();
            for piece in chars.chunks(size) {
                shown.push_str(&gate.push(&piece.iter().collect::<String>()));
            }
            shown.push_str(&gate.finish());
            assert_eq!(shown, "The answer is below.\n\nAfter.", "chunks of {size}");
        }
    }

    #[test]
    fn the_gate_lets_ordinary_angle_brackets_through() {
        let mut gate = Gate::default();
        let mut shown = gate.push("a < b and <");
        assert_eq!(shown, "a < b and ");
        shown.push_str(&gate.push("div> c <|"));
        shown.push_str(&gate.push("x"));
        shown.push_str(&gate.finish());
        assert_eq!(shown, "a < b and <div> c <|x");
    }
}
