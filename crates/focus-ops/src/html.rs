const DROPPED: &[&str] = &[
    "script", "style", "head", "title", "template", "noscript", "iframe", "object", "svg", "math",
    "select", "textarea",
];
const BLOCKS: &[&str] = &[
    "p",
    "div",
    "section",
    "article",
    "header",
    "footer",
    "blockquote",
    "table",
    "thead",
    "tbody",
    "tr",
    "dl",
    "dt",
    "dd",
    "hr",
    "center",
    "form",
    "figure",
    "figcaption",
    "address",
    "main",
    "nav",
    "aside",
];
const HEADINGS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6"];
const MAX_LIST_DEPTH: usize = 8;
const MAX_MARKS: usize = 32;
const MAX_TAG: usize = 4096;

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Strong,
    Emphasis,
    Code,
    Link,
}

struct Mark {
    style: Style,
    start: usize,
    href: Option<String>,
}

#[derive(Clone, Copy)]
enum List {
    Bullet,
    Numbered(u32),
}

struct Writer {
    out: String,
    line: String,
    marks: Vec<Mark>,
    lists: Vec<List>,
    item: Option<String>,
    pre: Option<String>,
    dropped: Option<String>,
    limit: usize,
    full: bool,
}

pub(crate) fn to_markdown(html: &str, limit: usize) -> String {
    let mut writer = Writer {
        out: String::new(),
        line: String::new(),
        marks: Vec::new(),
        lists: Vec::new(),
        item: None,
        pre: None,
        dropped: None,
        limit,
        full: false,
    };
    let mut rest = html;
    while !rest.is_empty() && !writer.full {
        if let Some(name) = writer.dropped.take() {
            rest = past_closing(rest, &name);
            continue;
        }
        match rest.find('<') {
            Some(0) => rest = writer.markup(rest),
            Some(at) => {
                writer.text(&rest[..at]);
                rest = &rest[at..];
            }
            None => {
                writer.text(rest);
                rest = "";
            }
        }
    }
    writer.finish()
}

fn skip_past<'a>(text: &'a str, end: &str) -> &'a str {
    text.find(end).map_or("", |at| &text[at + end.len()..])
}

fn past_closing<'a>(text: &'a str, name: &str) -> &'a str {
    for (at, _) in text.match_indices("</") {
        let after = &text.as_bytes()[at + 2..];
        let named = after.len() >= name.len()
            && after[..name.len()].eq_ignore_ascii_case(name.as_bytes())
            && after
                .get(name.len())
                .is_none_or(|b| !b.is_ascii_alphanumeric());
        if named {
            return skip_past(&text[at..], ">");
        }
    }
    ""
}

struct Tag<'a> {
    name: String,
    closing: bool,
    attributes: &'a str,
}

fn read_tag(text: &str) -> Option<(Tag<'_>, &str)> {
    let inner = text.strip_prefix('<')?;
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(after) => (true, after),
        None => (false, inner),
    };
    if !inner.starts_with(|c: char| c.is_ascii_alphabetic()) {
        return None;
    }
    let name_end = inner
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(inner.len());
    let name = inner[..name_end].to_ascii_lowercase();
    let mut quote: Option<char> = None;
    for (i, c) in inner[name_end..].char_indices() {
        if i > MAX_TAG {
            return None;
        }
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '>' => {
                let at = name_end + i;
                let tag = Tag {
                    name,
                    closing,
                    attributes: &inner[name_end..at],
                };
                return Some((tag, &inner[at + 1..]));
            }
            None => {}
        }
    }
    None
}

fn attribute(attributes: &str, wanted: &str) -> Option<String> {
    let mut rest = attributes;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        if rest.is_empty() {
            return None;
        }
        let name_end = rest
            .find(|c: char| c.is_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len());
        let name = &rest[..name_end];
        rest = rest[name_end..].trim_start();
        let value = match rest.strip_prefix('=') {
            None => String::new(),
            Some(after) => {
                let after = after.trim_start();
                let (value, remaining) = match after.chars().next() {
                    Some(q @ ('"' | '\'')) => {
                        let body = &after[1..];
                        match body.find(q) {
                            Some(end) => (&body[..end], &body[end + 1..]),
                            None => (body, ""),
                        }
                    }
                    _ => {
                        let end = after.find(char::is_whitespace).unwrap_or(after.len());
                        (&after[..end], &after[end..])
                    }
                };
                rest = remaining;
                decode_entities(value)
            }
        };
        if name.eq_ignore_ascii_case(wanted) {
            return Some(value);
        }
    }
}

pub(crate) fn decode_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest
            .char_indices()
            .take(12)
            .find(|(_, c)| *c == ';')
            .map(|(i, _)| i);
        let decoded = end.and_then(|end| entity(&rest[1..end]).map(|c| (c, end)));
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    let numeric = |digits: &str, radix: u32| {
        u32::from_str_radix(digits, radix).ok().map(|n| {
            char::from_u32(n)
                .filter(|c| *c != '\0')
                .unwrap_or('\u{fffd}')
        })
    };
    if let Some(hex) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
        return numeric(hex, 16);
    }
    if let Some(decimal) = name.strip_prefix('#') {
        return numeric(decimal, 10);
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "copy" => '\u{a9}',
        "reg" => '\u{ae}',
        "hellip" => '\u{2026}',
        "laquo" => '\u{ab}',
        "raquo" => '\u{bb}',
        "middot" => '\u{b7}',
        _ => return None,
    })
}

pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let doubled = matches!(c, '=' | '%') && chars.peek() == Some(&c);
        if doubled
            || matches!(
                c,
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '$' | '~' | '&' | '^'
            )
        {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn longest_run(text: &str, wanted: char) -> usize {
    let mut longest = 0;
    let mut current = 0;
    for c in text.chars() {
        if c == wanted {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

pub(crate) fn code_span(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }
    let ticks = "`".repeat(longest_run(text, '`') + 1);
    let pad = if text.starts_with('`') || text.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{ticks}{pad}{text}{pad}{ticks}")
}

pub(crate) fn fenced(language: &str, text: &str) -> String {
    let fence = "`".repeat(longest_run(text, '`').max(2) + 1);
    let body = text.trim_end_matches(['\n', ' ', '\t']);
    format!("{fence}{language}\n{body}\n{fence}")
}

fn safe_url(href: &str) -> Option<String> {
    let href = href.trim();
    let lower = href.to_ascii_lowercase();
    if !(lower.starts_with("https://")
        || lower.starts_with("http://")
        || lower.starts_with("mailto:"))
    {
        return None;
    }
    let mut out = String::with_capacity(href.len());
    for c in href.chars() {
        match c {
            ' ' | '<' | '>' | '(' | ')' | '"' | '\'' | '\\' | '`' | '[' | ']' => {
                out.push_str(&format!("%{:02X}", c as u32))
            }
            c if c.is_control() || c.is_whitespace() => {}
            c => out.push(c),
        }
    }
    Some(out)
}

fn guard_block_start(text: &str) -> String {
    if text.starts_with(['-', '+']) {
        return format!("\\{text}");
    }
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && text[digits..].starts_with(['.', ')']) {
        return format!("{}\\{}", &text[..digits], &text[digits..]);
    }
    text.to_string()
}

impl Writer {
    fn markup<'a>(&mut self, text: &'a str) -> &'a str {
        if let Some(rest) = text.strip_prefix("<!--") {
            return skip_past(rest, "-->");
        }
        if text.starts_with("<!") || text.starts_with("<?") {
            return skip_past(text, ">");
        }
        let Some((tag, rest)) = read_tag(text) else {
            self.text("<");
            return &text[1..];
        };
        if self.pre.is_some() {
            match (tag.name.as_str(), tag.closing) {
                ("pre", true) => self.close_pre(),
                ("br", _) => self.text("\n"),
                _ => {}
            }
            return rest;
        }
        let self_closing = tag.attributes.trim_end().ends_with('/');
        if DROPPED.contains(&tag.name.as_str()) {
            if !tag.closing && !self_closing {
                self.dropped = Some(tag.name);
            }
            return rest;
        }
        self.tag(&tag);
        rest
    }

    fn tag(&mut self, tag: &Tag) {
        let name = tag.name.as_str();
        match (name, tag.closing) {
            ("br", _) => {
                if self.item.is_some() {
                    self.push_space();
                } else {
                    self.end_block();
                }
            }
            ("pre", false) => {
                self.end_block();
                self.pre = Some(String::new());
            }
            ("ul", false) | ("ol", false) => {
                self.end_block();
                if self.lists.len() < MAX_LIST_DEPTH {
                    self.lists.push(if name == "ul" {
                        List::Bullet
                    } else {
                        List::Numbered(0)
                    });
                }
            }
            ("ul", true) | ("ol", true) => {
                self.end_block();
                self.lists.pop();
            }
            ("li", false) => {
                self.end_block();
                self.item = Some(self.item_marker());
            }
            ("li", true) => self.end_block(),
            ("b" | "strong", false) => self.open(Style::Strong, None),
            ("i" | "em", false) => self.open(Style::Emphasis, None),
            ("code" | "tt" | "kbd" | "samp" | "var", false) => self.open(Style::Code, None),
            ("a", false) => self.open(Style::Link, attribute(tag.attributes, "href")),
            ("b" | "strong", true) => self.close(Style::Strong),
            ("i" | "em", true) => self.close(Style::Emphasis),
            ("code" | "tt" | "kbd" | "samp" | "var", true) => self.close(Style::Code),
            ("a", true) => self.close(Style::Link),
            ("td" | "th", false) => self.push_space(),
            (heading, false) if HEADINGS.contains(&heading) => {
                self.end_block();
                self.open(Style::Strong, None);
            }
            (heading, true) if HEADINGS.contains(&heading) => self.end_block(),
            (block, _) if BLOCKS.contains(&block) => self.end_block(),
            _ => {}
        }
    }

    fn item_marker(&mut self) -> String {
        let depth = self.lists.len().saturating_sub(1);
        let indent = "    ".repeat(depth);
        match self.lists.last_mut() {
            Some(List::Numbered(n)) => {
                *n += 1;
                format!("{indent}{n}. ")
            }
            _ => format!("{indent}- "),
        }
    }

    fn in_code(&self) -> bool {
        self.marks.iter().any(|m| m.style == Style::Code)
    }

    fn open(&mut self, style: Style, href: Option<String>) {
        if self.in_code() || self.marks.len() >= MAX_MARKS {
            return;
        }
        self.marks.push(Mark {
            style,
            start: self.line.len(),
            href,
        });
    }

    fn close(&mut self, style: Style) {
        let Some(position) = self.marks.iter().rposition(|m| m.style == style) else {
            return;
        };
        if style != Style::Code && self.in_code() && self.marks[position..].len() > 1 {
            return;
        }
        while self.marks.len() > position + 1 {
            if let Some(inner) = self.marks.pop() {
                self.apply(inner);
            }
        }
        if let Some(mark) = self.marks.pop() {
            self.apply(mark);
        }
    }

    fn apply(&mut self, mark: Mark) {
        let start = mark.start.min(self.line.len());
        if !self.line.is_char_boundary(start) {
            return;
        }
        let inside = self.line.split_off(start);
        let trimmed = inside.trim();
        if trimmed.is_empty() {
            self.line.push_str(&inside);
            return;
        }
        let leading = if inside.starts_with(char::is_whitespace) {
            " "
        } else {
            ""
        };
        let trailing = if inside.ends_with(char::is_whitespace) {
            " "
        } else {
            ""
        };
        let wrapped = match mark.style {
            Style::Strong => format!("**{trimmed}**"),
            Style::Emphasis => format!("*{trimmed}*"),
            Style::Code => code_span(trimmed),
            Style::Link => match mark.href.as_deref().and_then(safe_url) {
                Some(url) => format!("[{trimmed}]({url})"),
                None => trimmed.to_string(),
            },
        };
        self.line.push_str(leading);
        self.line.push_str(&wrapped);
        self.line.push_str(trailing);
    }

    fn push_space(&mut self) {
        if !self.line.is_empty() && !self.line.ends_with(' ') {
            self.line.push(' ');
        }
    }

    fn text(&mut self, raw: &str) {
        if self.dropped.is_some() {
            return;
        }
        let decoded = decode_entities(raw);
        if let Some(pre) = &mut self.pre {
            pre.extend(
                decoded
                    .chars()
                    .filter(|c| !c.is_control() || *c == '\n' || *c == '\t'),
            );
            if pre.len() > self.limit {
                self.close_pre();
            }
            return;
        }
        let code = self.in_code();
        let mut word = String::new();
        for c in decoded.chars() {
            if c.is_whitespace() || c.is_control() {
                self.push_word(&mut word, code);
                self.push_space();
            } else {
                word.push(c);
            }
        }
        self.push_word(&mut word, code);
        if self.line.len() > self.limit {
            self.end_block();
        }
    }

    fn push_word(&mut self, word: &mut String, code: bool) {
        if word.is_empty() {
            return;
        }
        if code {
            self.line.push_str(word);
        } else {
            self.line.push_str(&escape(word));
        }
        word.clear();
    }

    fn close_pre(&mut self) {
        if let Some(pre) = self.pre.take() {
            let body = pre.trim_matches('\n');
            if !body.trim().is_empty() {
                self.push_block(fenced("", body));
            }
        }
    }

    fn end_block(&mut self) {
        while let Some(mark) = self.marks.pop() {
            self.apply(mark);
        }
        let line = std::mem::take(&mut self.line);
        let text = line.trim();
        let marker = self.item.take();
        if text.is_empty() {
            return;
        }
        let text = guard_block_start(text);
        let block = match marker {
            Some(marker) => format!("{marker}{text}"),
            None => text,
        };
        self.push_block(block);
    }

    fn push_block(&mut self, block: String) {
        if self.full {
            return;
        }
        let is_item = block.trim_start().starts_with("- ")
            || block
                .trim_start()
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let previous_is_item = self
            .out
            .rsplit('\n')
            .find(|l| !l.is_empty())
            .is_some_and(|l| {
                let l = l.trim_start();
                l.starts_with("- ")
                    || l.split_once(". ").is_some_and(|(n, _)| {
                        !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
                    })
            });
        if !self.out.is_empty() {
            self.out
                .push_str(if is_item && previous_is_item && !self.lists.is_empty() {
                    "\n"
                } else {
                    "\n\n"
                });
        }
        if self.out.len() + block.len() > self.limit {
            self.out.push('\u{2026}');
            self.full = true;
            return;
        }
        self.out.push_str(&block);
    }

    fn finish(mut self) -> String {
        self.close_pre();
        self.end_block();
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn md(html: &str) -> String {
        to_markdown(html, 64 * 1024)
    }

    #[test]
    fn paragraphs_breaks_and_inline_styles() {
        assert_eq!(
            md("<p>First <b>bold</b> and <i>slanted</i>.</p><p>Second</p>"),
            "First **bold** and *slanted*.\n\nSecond"
        );
        assert_eq!(
            md("The value of the <b>q</b> parameter.<br><br>A second part."),
            "The value of the **q** parameter.\n\nA second part."
        );
        assert_eq!(md("<b> padded </b>word"), "**padded** word");
        assert_eq!(md("<b></b>empty"), "empty");
        assert_eq!(
            md("<h4>Issue  background</h4>text"),
            "**Issue background**\n\ntext"
        );
        assert_eq!(md("  spaced\n\n   out \t text "), "spaced out text");
    }

    #[test]
    fn lists_nest_and_number() {
        assert_eq!(
            md("<ul><li>one</li><li>two<ul><li>inner</li></ul></li></ul>"),
            "- one\n- two\n    - inner"
        );
        assert_eq!(
            md("<p>Steps:</p><ol><li>first</li><li>second</li></ol><p>After.</p>"),
            "Steps:\n\n1. first\n2. second\n\nAfter."
        );
    }

    #[test]
    fn links_keep_only_web_and_mail_addresses() {
        assert_eq!(
            md(
                r#"<a href="https://portswigger.net/web-security/cross-site-scripting">Cross-site scripting</a>"#
            ),
            "[Cross-site scripting](https://portswigger.net/web-security/cross-site-scripting)"
        );
        assert_eq!(
            md(r#"<a href="javascript:alert(1)">click</a> <a href='data:text/html,x'>data</a>"#),
            "click data"
        );
        assert_eq!(
            md(r#"<a href="https://x.test/a b)(c">t</a>"#),
            "[t](https://x.test/a%20b%29%28c)"
        );
        assert_eq!(
            md(r#"<a href="https://x.test/?a=1&amp;b=2">x</a>"#),
            "[x](https://x.test/?a=1&b=2)"
        );
    }

    #[test]
    fn code_keeps_its_text_and_pre_becomes_a_fence() {
        assert_eq!(md("Use <code>a*b_c</code> now"), "Use `a*b_c` now");
        assert_eq!(md("<code>x`y</code>"), "``x`y``");
        assert_eq!(
            md("<pre>line one\n  &lt;tag&gt;\n```\n</pre>"),
            "````\nline one\n  <tag>\n```\n````"
        );
    }

    #[test]
    fn raw_html_never_survives() {
        let out = md(
            "<p>Payload <b>abc&lt;script&gt;alert(1)&lt;/script&gt;xyz</b></p>\
             <script>steal()</script><style>p{}</style><iframe src=x>inner</iframe>\
             <img src=https://tracker.test/x.png onerror=alert(1)><div onclick=\"x()\">kept</div>",
        );
        assert_eq!(
            out,
            "Payload **abc\\<script\\>alert(1)\\</script\\>xyz**\n\nkept"
        );
        assert!(!out.contains("steal") && !out.contains("tracker"));
        assert_eq!(md("a < b and c<d"), "a \\< b and c\\<d");
        assert_eq!(md("<!-- hidden --><!DOCTYPE html>shown"), "shown");
    }

    #[test]
    fn markdown_and_vault_syntax_are_escaped() {
        assert_eq!(
            md("![[secret]] #tag $x$ ==mark== %%c%% |a| ~s~ under_score"),
            "!\\[\\[secret\\]\\] \\#tag \\$x\\$ \\==mark\\== \\%%c\\%% \\|a\\| \\~s\\~ under\\_score"
        );
        assert_eq!(
            md("<p>- not a list</p><p>1. nor this</p><ul><li>+ x</li></ul>"),
            "\\- not a list\n\n1\\. nor this\n\n- \\+ x"
        );
    }

    #[test]
    fn entities_decode_and_malformed_markup_does_not_panic() {
        assert_eq!(
            md("caf&#233; &#x263A; &bogus; &amp;"),
            "caf\u{e9} \u{263a} \\&bogus; \\&"
        );
        assert_eq!(
            md("&#0; &#xD800; &#99999999999;"),
            "\u{fffd} \u{fffd} \\&\\#99999999999;"
        );
        for broken in [
            "<",
            "<b",
            "<a href=\"",
            "<a href='x",
            "</",
            "<!--",
            "<p><b><i>x",
            "</b></i>y",
            "<ul><li>",
            "<pre>never closed",
            "<script>never closed",
            "\u{e9}<\u{e9}>\u{e9}",
            "<a href=https://x.test>t",
            "&",
            "&#",
            "&#x;",
            "<ol><li>a<ol><li>b",
        ] {
            let _ = md(broken);
        }
        assert_eq!(md("<p><b><i>x"), "***x***");
        let deep = "<ul><li>".repeat(500) + "deep";
        assert!(md(&deep).ends_with("- deep"));
    }

    #[test]
    fn hostile_markup_stays_linear() {
        let unterminated = "<a \"".repeat(200_000);
        let started = std::time::Instant::now();
        let out = to_markdown(&unterminated, 1024);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        assert!(out.len() <= 1024 + 8);
        let hidden = format!("<script>{}", "<a \"".repeat(200_000));
        assert_eq!(to_markdown(&hidden, 1024), "");
        let closed = format!("<SCRIPT>{}</scripts></Script >after", "<a \"".repeat(1000));
        assert_eq!(to_markdown(&closed, 1024), "after");
        let long_pre = format!("<pre>{}", "line\n".repeat(100_000));
        assert!(to_markdown(&long_pre, 1024).ends_with('\u{2026}'));
        let one_paragraph = "word ".repeat(100_000);
        let out = to_markdown(&one_paragraph, 1024);
        assert!(
            out.len() <= 1024 + 8 && out.ends_with('\u{2026}'),
            "{}",
            out.len()
        );
    }

    #[test]
    fn output_stops_at_the_limit() {
        let html = "<p>paragraph of text</p>".repeat(1000);
        let out = to_markdown(&html, 200);
        assert!(out.len() < 260, "{}", out.len());
        assert!(out.ends_with('\u{2026}'));
    }
}
