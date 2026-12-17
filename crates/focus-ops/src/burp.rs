use std::path::{Path, PathBuf};

use base64::Engine as _;

use crate::frontmatter::Document;
use crate::{OpsError, Result, Severity, findings, fsutil, html, sections};

pub const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_ISSUES: usize = 20_000;
const MAX_NODES: u32 = 4_000_000;
const MAX_FIELD: usize = 32 * 1024;
const MAX_MESSAGE: usize = 4 * 1024;
const MAX_EXCHANGES: usize = 2;
const MAX_ITEMS: usize = 200;
const MAX_LINE: usize = 300;
const BINARY_SAMPLE: usize = 4096;

#[derive(Debug, Clone, PartialEq)]
pub struct Exchange {
    pub request: Option<String>,
    pub response: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub kind: String,
    pub name: String,
    pub host: String,
    pub ip: Option<String>,
    pub path: String,
    pub location: String,
    pub severity: Severity,
    pub false_positive: bool,
    pub confidence: String,
    pub background: String,
    pub remediation: String,
    pub detail: String,
    pub detail_items: Vec<String>,
    pub remediation_detail: String,
    pub references: String,
    pub classifications: String,
    pub cwe: Vec<String>,
    pub exchanges: Vec<Exchange>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImportReport {
    pub created: Vec<String>,
    pub extended: Vec<String>,
    pub skipped: usize,
    pub false_positives: usize,
}

fn invalid(message: impl Into<String>) -> OpsError {
    OpsError::Invalid(message.into())
}

pub fn looks_like_burp(text: &str) -> bool {
    let head: String = text.chars().take(8192).collect();
    head.contains("<issues") && (head.contains("burpVersion") || head.contains("<issue>"))
}

fn comment_end(bytes: &[u8], from: usize) -> Option<usize> {
    bytes[from..]
        .windows(3)
        .position(|w| w == b"-->")
        .map(|at| from + at + 3)
}

fn doctype_end(text: &str, start: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = start + "<!DOCTYPE".len();
    let mut depth = 0usize;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(b"<!--") {
            i = comment_end(bytes, i + 4)?;
            continue;
        }
        match b {
            b'"' | b'\'' => quote = Some(b),
            b'[' => depth += 1,
            b']' => depth = depth.saturating_sub(1),
            b'>' if depth == 0 => return Some(i + 1),
            _ => {}
        }
        i += 1;
    }
    None
}

fn doctype(text: &str) -> Result<Option<(usize, usize)>> {
    let bytes = text.as_bytes();
    let mut at = 0;
    loop {
        while at < bytes.len() && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let rest = &bytes[at..];
        if rest.starts_with(b"<?") {
            match rest.windows(2).position(|w| w == b"?>") {
                Some(end) => at += end + 2,
                None => return Ok(None),
            }
        } else if rest.starts_with(b"<!--") {
            match comment_end(bytes, at + 4) {
                Some(end) => at = end,
                None => return Ok(None),
            }
        } else if rest.starts_with(b"<!DOCTYPE") {
            let end = doctype_end(text, at)
                .ok_or_else(|| invalid("unreadable Burp export: unterminated DOCTYPE"))?;
            return Ok(Some((at, end)));
        } else {
            return Ok(None);
        }
    }
}

fn without_doctype(text: &str) -> Result<std::borrow::Cow<'_, str>> {
    let Some((start, end)) = doctype(text)? else {
        return Ok(std::borrow::Cow::Borrowed(text));
    };
    if text[start..end].contains("<!ENTITY") {
        return Err(invalid(
            "Burp export refused: it declares XML entities, which Burp never writes",
        ));
    }
    Ok(std::borrow::Cow::Owned(format!(
        "{}{}",
        &text[..start],
        &text[end..]
    )))
}

pub fn parse(text: &str) -> Result<Vec<Issue>> {
    if text.len() > MAX_BYTES {
        return Err(invalid(format!(
            "Burp export too large: {} bytes, at most {MAX_BYTES}",
            text.len()
        )));
    }
    let text = without_doctype(text.trim_start_matches('\u{feff}'))?;
    let options = roxmltree::ParsingOptions {
        allow_dtd: false,
        nodes_limit: MAX_NODES,
        entity_resolver: None,
    };
    let doc =
        roxmltree::Document::parse_with_options(&text, options).map_err(|e| OpsError::Parse {
            file: PathBuf::new(),
            message: format!("unreadable Burp XML: {e}"),
        })?;
    let root = doc.root_element();
    if !root.has_tag_name("issues") {
        return Err(invalid(
            "not a Burp Suite export: the root element is not <issues> (use Report selected issues, XML)",
        ));
    }
    let nodes: Vec<_> = root
        .children()
        .filter(|n| n.has_tag_name("issue"))
        .collect();
    if nodes.len() > MAX_ISSUES {
        return Err(invalid(format!(
            "Burp export with {} issues, at most {MAX_ISSUES}",
            nodes.len()
        )));
    }
    Ok(nodes.into_iter().map(read_issue).collect())
}

type Node<'a> = roxmltree::Node<'a, 'a>;

fn child<'a>(node: Node<'a>, name: &str) -> Option<Node<'a>> {
    node.children().find(|c| c.has_tag_name(name))
}

fn text_of(node: Node) -> String {
    node.children()
        .filter(|c| c.is_text())
        .filter_map(|c| c.text())
        .collect()
}

fn field(node: Node, name: &str) -> String {
    child(node, name).map(text_of).unwrap_or_default()
}

fn one_line(text: &str) -> String {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|w| !w.is_empty())
        .collect();
    words.join(" ").chars().take(MAX_LINE).collect()
}

fn markdown(node: Node, name: &str) -> String {
    html::to_markdown(&field(node, name), MAX_FIELD)
}

fn severity_of(text: &str) -> (Severity, bool) {
    match text.trim().to_ascii_lowercase().as_str() {
        "critical" => (Severity::Critical, false),
        "high" => (Severity::High, false),
        "medium" => (Severity::Medium, false),
        "low" => (Severity::Low, false),
        "false positive" => (Severity::Info, true),
        _ => (Severity::Info, false),
    }
}

fn cwe_ids(html_text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let upper = html_text.to_ascii_uppercase();
    for part in upper.split("CWE-").skip(1) {
        let digits: String = part
            .chars()
            .take_while(char::is_ascii_digit)
            .take(6)
            .collect();
        if let Some(id) = crate::cwe::normalize(&digits)
            && !out.contains(&id)
        {
            out.push(id);
        }
    }
    out
}

fn read_issue(node: Node) -> Issue {
    let (severity, false_positive) = severity_of(&field(node, "severity"));
    let host_node = child(node, "host");
    let detail_items = child(node, "issueDetailItems")
        .map(|items| {
            items
                .children()
                .filter(|c| c.has_tag_name("issueDetailItem"))
                .take(MAX_ITEMS)
                .map(|item| html::to_markdown(&text_of(item), MAX_LINE * 4))
                .filter(|item| !item.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let exchanges = node
        .children()
        .filter(|c| c.has_tag_name("requestresponse"))
        .map(|pair| Exchange {
            request: child(pair, "request").and_then(message_of),
            response: child(pair, "response").and_then(message_of),
        })
        .filter(|e| e.request.is_some() || e.response.is_some())
        .take(MAX_EXCHANGES)
        .collect();
    let classifications = field(node, "vulnerabilityClassifications");
    Issue {
        kind: one_line(&field(node, "type")),
        name: one_line(&field(node, "name")),
        host: one_line(&host_node.map(text_of).unwrap_or_default()),
        ip: host_node
            .and_then(|h| h.attribute("ip"))
            .map(one_line)
            .filter(|ip| !ip.is_empty()),
        path: one_line(&field(node, "path")),
        location: one_line(&field(node, "location")),
        severity,
        false_positive,
        confidence: one_line(&field(node, "confidence")),
        background: markdown(node, "issueBackground"),
        remediation: markdown(node, "remediationBackground"),
        detail: markdown(node, "issueDetail"),
        detail_items,
        remediation_detail: markdown(node, "remediationDetail"),
        references: markdown(node, "references"),
        cwe: cwe_ids(&classifications),
        classifications: html::to_markdown(&classifications, MAX_FIELD),
        exchanges,
    }
}

fn message_of(node: Node) -> Option<String> {
    let raw = text_of(node);
    let bytes = if node.attribute("base64") == Some("true") {
        let compact: Vec<u8> = raw.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        match base64::engine::general_purpose::STANDARD.decode(&compact) {
            Ok(bytes) => bytes,
            Err(_) => return Some("[undecodable base64 content]".to_string()),
        }
    } else {
        raw.into_bytes()
    };
    (!bytes.is_empty()).then(|| render_message(&bytes))
}

fn is_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(BINARY_SAMPLE)];
    let controls = sample
        .iter()
        .filter(|b| **b < 0x20 && !matches!(b, b'\t' | b'\n' | b'\r' | 0x0c))
        .count();
    sample.contains(&0) || controls * 20 > sample.len()
}

fn clean(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

fn split_head(bytes: &[u8]) -> (&[u8], &[u8]) {
    let crlf = bytes.windows(4).position(|w| w == b"\r\n\r\n");
    let lf = bytes.windows(2).position(|w| w == b"\n\n");
    match (crlf, lf) {
        (Some(c), Some(l)) if l < c => (&bytes[..l], &bytes[l + 2..]),
        (Some(c), _) => (&bytes[..c], &bytes[c + 4..]),
        (None, Some(l)) => (&bytes[..l], &bytes[l + 2..]),
        (None, None) => (bytes, &[]),
    }
}

fn render_message(bytes: &[u8]) -> String {
    let (head, body) = split_head(bytes);
    let mut text = clean(head);
    if !body.is_empty() {
        text.push_str("\n\n");
        if is_binary(body) {
            text.push_str(&format!("[binary content, {} bytes]", body.len()));
        } else {
            text.push_str(&clean(body));
        }
    }
    let text = text.trim_end().to_string();
    if text.len() <= MAX_MESSAGE {
        return text;
    }
    let mut cut = MAX_MESSAGE;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    if let Some(line) = text[..cut].rfind('\n').filter(|at| *at > MAX_MESSAGE / 2) {
        cut = line;
    }
    format!(
        "{}\n[{} more bytes not shown]",
        &text[..cut],
        text.len() - cut
    )
}

fn location_key(issue: &Issue) -> String {
    if issue.location.is_empty() {
        issue.path.clone()
    } else {
        issue.location.clone()
    }
}

fn same_finding(kind: &str, name: &str, host: &str, issue: &Issue) -> bool {
    let host_of = |h: &str| h.trim_end_matches('/').to_ascii_lowercase();
    kind == issue.kind
        && name.eq_ignore_ascii_case(&issue.name)
        && host_of(host) == host_of(&issue.host)
}

fn host_name(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let authority = authority.rsplit_once('@').map_or(authority, |(_, a)| a);
    if let Some(inner) = authority.strip_prefix('[') {
        return inner.split(']').next().unwrap_or(inner).to_string();
    }
    authority.split(':').next().unwrap_or(authority).to_string()
}

fn assets(issue: &Issue) -> Vec<String> {
    let mut out = Vec::new();
    let name = host_name(&issue.host);
    if !name.is_empty() {
        out.push(name);
    }
    if let Some(ip) = &issue.ip
        && !out.contains(ip)
    {
        out.push(ip.clone());
    }
    out
}

fn url(issue: &Issue) -> String {
    let host = issue.host.trim_end_matches('/');
    if issue.path.is_empty() {
        host.to_string()
    } else if issue.path.starts_with('/') {
        format!("{host}{}", issue.path)
    } else {
        format!("{host}/{}", issue.path)
    }
}

fn location_block(issue: &Issue) -> String {
    let mut parts = vec![format!("### {}", html::escape(&location_key(issue)))];
    let mut facts = vec![format!("- URL: {}", html::code_span(&url(issue)))];
    if !issue.confidence.is_empty() {
        facts.push(format!("- Confidence: {}", html::escape(&issue.confidence)));
    }
    parts.push(facts.join("\n"));
    if !issue.detail.is_empty() {
        parts.push(issue.detail.clone());
    }
    if !issue.detail_items.is_empty() {
        parts.push(
            issue
                .detail_items
                .iter()
                .map(|item| format!("- {}", item.replace('\n', " ")))
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    for exchange in &issue.exchanges {
        for (label, message) in [
            ("Request", &exchange.request),
            ("Response", &exchange.response),
        ] {
            if let Some(message) = message {
                parts.push(format!("**{label}**"));
                parts.push(html::fenced("http", message));
            }
        }
    }
    parts.join("\n\n")
}

fn join_unique(parts: impl IntoIterator<Item = String>) -> String {
    let mut seen: Vec<String> = Vec::new();
    for part in parts {
        if !part.is_empty() && !seen.contains(&part) {
            seen.push(part);
        }
    }
    seen.join("\n\n")
}

fn fill(body: &str, section: &str, content: &str) -> String {
    if content.trim().is_empty() {
        return body.to_string();
    }
    sections::insert_in_section(body, section, content).unwrap_or_else(|| {
        format!(
            "{}\n\n## {section}\n\n{content}\n",
            body.trim_end_matches('\n')
        )
    })
}

fn first_heading(body: &str, title: &str) -> String {
    match body.split_once('\n') {
        Some((first, rest)) if first.starts_with("# ") => {
            format!("# {}\n{rest}", html::escape(title))
        }
        _ => body.to_string(),
    }
}

struct Group<'a> {
    issues: Vec<&'a Issue>,
}

impl Group<'_> {
    fn first(&self) -> &Issue {
        self.issues[0]
    }

    fn matches(&self, issue: &Issue) -> bool {
        let first = self.first();
        same_finding(&first.kind, &first.name, &first.host, issue)
    }

    fn has_location(&self, issue: &Issue) -> bool {
        let key = location_key(issue);
        self.issues.iter().any(|i| location_key(i) == key)
    }
}

struct Known {
    path: PathBuf,
    id: String,
    kind: String,
    name: String,
    host: String,
    locations: Vec<String>,
}

fn known(engagement_dir: &Path) -> Vec<Known> {
    findings::list(engagement_dir)
        .into_iter()
        .filter_map(|finding| {
            let doc = Document::parse(&fsutil::read(&finding.path).ok()?);
            Some(Known {
                kind: doc.scalar("burp_type")?,
                name: doc.scalar("burp_name").unwrap_or_default(),
                host: doc.scalar("burp_host").unwrap_or_default(),
                locations: doc.list("burp_locations"),
                path: finding.path,
                id: finding.id,
            })
        })
        .collect()
}

fn create(engagement_dir: &Path, group: &Group) -> Result<String> {
    let first = group.first();
    let title = if first.name.is_empty() {
        format!("Burp issue {}", first.kind)
    } else {
        first.name.clone()
    };
    let severity = group
        .issues
        .iter()
        .map(|i| i.severity)
        .max()
        .unwrap_or(Severity::Info);
    let mut cwe: Vec<String> = Vec::new();
    for id in group.issues.iter().flat_map(|i| i.cwe.iter()) {
        if !cwe.contains(id) {
            cwe.push(id.clone());
        }
    }
    let evidence = group
        .issues
        .iter()
        .map(|i| location_block(i))
        .collect::<Vec<_>>()
        .join("\n\n");
    let remediation = join_unique(
        std::iter::once(first.remediation.clone())
            .chain(group.issues.iter().map(|i| i.remediation_detail.clone())),
    );
    let references = join_unique([first.references.clone(), first.classifications.clone()]);
    let locations: Vec<String> = group.issues.iter().map(|i| location_key(i)).collect();
    let finding = findings::create_with(engagement_dir, &title, severity, |doc| {
        doc.set_list("assets", &assets(first));
        if !cwe.is_empty() {
            doc.set_list("cwe", &cwe);
        }
        doc.set_scalar("burp_type", Some(&first.kind));
        doc.set_scalar("burp_name", Some(&first.name));
        doc.set_scalar("burp_host", Some(&first.host));
        doc.set_list("burp_locations", &locations);
        let mut body = first_heading(doc.body(), &title);
        body = fill(&body, "Description", &first.background);
        body = fill(&body, "Evidence", &evidence);
        body = fill(&body, "Remediation", &remediation);
        body = fill(&body, "References", &references);
        doc.set_body(body);
    })?;
    Ok(finding.id)
}

fn extend(known: &Known, fresh: &[&Issue]) -> Result<()> {
    let mut doc = Document::parse(&fsutil::read(&known.path)?);
    let mut body = doc.body().to_string();
    for issue in fresh {
        body = fill(&body, "Evidence", &location_block(issue));
    }
    doc.set_body(body);
    let mut locations = known.locations.clone();
    locations.extend(fresh.iter().map(|i| location_key(i)));
    doc.set_list("burp_locations", &locations);
    fsutil::write_atomic(&known.path, &doc.render())
}

pub fn import(engagement_dir: &Path, issues: &[Issue]) -> Result<ImportReport> {
    let mut report = ImportReport::default();
    let mut groups: Vec<Group> = Vec::new();
    for issue in issues {
        if issue.false_positive {
            report.false_positives += 1;
            continue;
        }
        match groups.iter_mut().find(|g| g.matches(issue)) {
            Some(group) if group.has_location(issue) => report.skipped += 1,
            Some(group) => group.issues.push(issue),
            None => groups.push(Group {
                issues: vec![issue],
            }),
        }
    }
    let existing = known(engagement_dir);
    for group in &groups {
        let first = group.first();
        match existing
            .iter()
            .find(|k| same_finding(&k.kind, &k.name, &k.host, first))
        {
            None => report.created.push(create(engagement_dir, group)?),
            Some(known) => {
                let fresh: Vec<&Issue> = group
                    .issues
                    .iter()
                    .copied()
                    .filter(|i| !known.locations.contains(&location_key(i)))
                    .collect();
                report.skipped += group.issues.len() - fresh.len();
                if !fresh.is_empty() {
                    extend(known, &fresh)?;
                    report.extended.push(known.id.clone());
                }
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = include_str!("../tests/data/burp.xml");

    fn outside_fences(text: &str) -> Vec<&str> {
        let mut inside = false;
        let mut out = Vec::new();
        for line in text.lines() {
            if line.starts_with("```") {
                inside = !inside;
                continue;
            }
            if !inside {
                out.push(line);
            }
        }
        out
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn issue_fields_are_mapped() {
        let issues = parse(XML).unwrap();
        assert_eq!(issues.len(), 10);
        let xss = &issues[0];
        assert_eq!(
            (
                xss.kind.as_str(),
                xss.name.as_str(),
                xss.host.as_str(),
                xss.ip.as_deref(),
                xss.path.as_str(),
                xss.location.as_str(),
                xss.severity,
                xss.confidence.as_str(),
            ),
            (
                "2097920",
                "Cross-site scripting (reflected)",
                "https://shop.example.test",
                Some("203.0.113.10"),
                "/search",
                "/search [q parameter]",
                Severity::High,
                "Certain",
            )
        );
        assert_eq!(xss.cwe, ["CWE-79", "CWE-80", "CWE-116", "CWE-159"]);
        assert!(xss.background.starts_with(
            "Reflected cross-site scripting vulnerabilities arise when data is copied"
        ));
        assert!(xss.background.contains("\n\nThe attacker-supplied code"));
        assert!(
            xss.detail
                .starts_with("The value of the **q** request parameter is copied"),
            "{}",
            xss.detail
        );
        assert!(
            xss.detail
                .contains("**8f3c1\\<script\\>alert(1)\\</script\\>b7a2e**"),
            "{}",
            xss.detail
        );
        assert!(xss.remediation.contains("\n\n- Input should be validated"));
        assert!(xss.references.contains(
            "- [Cross-site scripting](https://portswigger.net/web-security/cross-site-scripting)"
        ));
        assert!(xss.classifications.contains("CAPEC-591"));
        let severities: Vec<(Severity, bool)> = issues
            .iter()
            .map(|i| (i.severity, i.false_positive))
            .collect();
        assert_eq!(severities[4], (Severity::Low, false));
        assert_eq!(severities[5], (Severity::Info, false), "Information");
        assert_eq!(severities[8], (Severity::Info, true), "False positive");
        assert_eq!(
            issues[5].detail_items,
            ["support@example.test", "sales@example.test"]
        );
        assert_eq!(
            issues[3].host, "https://admin.example.test:8443",
            "the host keeps its port"
        );
        assert_eq!(
            issues[1].remediation_detail,
            "The application should handle errors in a generic manner and use `PreparedStatement` for the product query."
        );
    }

    #[test]
    fn requests_and_responses_are_decoded_and_trimmed() {
        let issues = parse(XML).unwrap();
        let search = &issues[0].exchanges[0];
        let request = search.request.as_deref().unwrap();
        assert!(request.starts_with(
            "GET /search?q=shoes8f3c1%3cscript%3ealert(1)%3c%2fscript%3eb7a2e HTTP/1.1\nHost: shop.example.test\n"
        ));
        assert!(!request.contains('\r'));
        let response = search.response.as_deref().unwrap();
        assert!(response.starts_with("HTTP/1.1 200 OK\n"));
        assert!(response.contains("\n\n<!DOCTYPE html>"));
        assert!(response.contains("<h1>Results for shoes8f3c1<script>alert(1)</script>b7a2e</h1>"));

        let sqli = &issues[1].exchanges;
        assert_eq!(sqli.len(), 2);
        let long = sqli[1].response.as_deref().unwrap();
        assert!(long.len() < MAX_MESSAGE + 64, "{}", long.len());
        assert!(long.ends_with("more bytes not shown]"), "{long}");
        assert!(long.starts_with("HTTP/1.1 200 OK\n"));

        let raw = &issues[4].exchanges[0];
        assert!(
            raw.request
                .as_deref()
                .unwrap()
                .starts_with("GET / HTTP/1.1\nHost: shop.example.test\n"),
            "a request written without base64"
        );
        assert!(
            raw.response
                .as_deref()
                .unwrap()
                .contains("Set-Cookie: session=")
        );

        let image = issues[7].exchanges[0].response.as_deref().unwrap();
        assert!(image.contains("Content-Type: image/png"));
        assert!(image.ends_with("[binary content, 801 bytes]"), "{image}");

        let broken = parse(
            "<issues><issue><requestresponse><request base64=\"true\">@@not base64@@</request>\
             <response base64=\"true\"></response></requestresponse></issue></issues>",
        )
        .unwrap();
        assert_eq!(
            broken[0].exchanges,
            [Exchange {
                request: Some("[undecodable base64 content]".into()),
                response: None
            }]
        );
    }

    #[test]
    fn issues_of_one_type_and_host_become_one_finding() {
        let dir = fsutil::test_dir("burp-import");
        let report = import(&dir, &parse(XML).unwrap()).unwrap();
        assert_eq!(
            report.created,
            [
                "F-001", "F-002", "F-003", "F-004", "F-005", "F-006", "F-007"
            ]
        );
        assert_eq!(
            (
                report.extended.len(),
                report.skipped,
                report.false_positives
            ),
            (0, 1, 1)
        );
        let listed = findings::list(&dir);
        let titles: Vec<(&str, Severity)> = listed
            .iter()
            .map(|f| (f.title.as_str(), f.severity))
            .collect();
        assert_eq!(
            titles,
            [
                ("Cross-site scripting (reflected)", Severity::High),
                ("SQL injection", Severity::High),
                ("Cross-site scripting (reflected)", Severity::High),
                ("Strict transport security not enforced", Severity::Low),
                ("Cookie without HttpOnly flag set", Severity::Low),
                ("Email addresses disclosed", Severity::Info),
                ("Cacheable HTTPS response", Severity::Info),
            ]
        );
        let xss = &listed[0];
        assert_eq!(xss.id, "F-001");
        assert_eq!(xss.assets, ["shop.example.test", "203.0.113.10"]);
        assert_eq!(xss.cwe, ["CWE-79", "CWE-80", "CWE-116", "CWE-159"]);
        assert_eq!(listed[2].assets, ["admin.example.test", "203.0.113.20"]);

        let text = read(&xss.path);
        let doc = Document::parse(&text);
        assert_eq!(
            doc.list("burp_locations"),
            ["/search [q parameter]", "/account/profile [name parameter]"]
        );
        assert_eq!(doc.scalar("burp_type").as_deref(), Some("2097920"));
        assert_eq!(
            doc.scalar("burp_host").as_deref(),
            Some("https://shop.example.test")
        );
        assert_eq!(doc.scalar("status").as_deref(), Some("draft"));
        let body = doc.body();
        let order: Vec<usize> = [
            "# Cross-site scripting (reflected)\n",
            "## Description\n\nReflected cross-site scripting",
            "## Evidence\n\n### /search \\[q parameter\\]\n\n- URL: `https://shop.example.test/search`\n- Confidence: Certain\n\nThe value of the **q**",
            "**Request**\n\n```http\nGET /search?q=",
            "**Response**\n\n```http\nHTTP/1.1 200 OK",
            "### /account/profile \\[name parameter\\]\n\n- URL: `https://shop.example.test/account/profile`\n- Confidence: Firm",
            "```http\nPOST /account/profile HTTP/1.1",
            "## Impact\n\n## Remediation\n\nIn most situations",
            "## References\n\n- [Cross-site scripting](https://portswigger.net/web-security/cross-site-scripting)",
            "- [CWE-79: Improper Neutralization",
        ]
        .iter()
        .map(|part| body.find(part).unwrap_or_else(|| panic!("{part}\n\n{body}")))
        .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}\n{body}");
        for line in outside_fences(body) {
            let unescaped = line
                .char_indices()
                .any(|(i, c)| c == '<' && !line[..i].ends_with('\\'));
            assert!(!unescaped, "raw markup outside a code block: {line}");
        }

        let sqli = read(&listed[1].path);
        assert!(sqli.contains("## Remediation\n\nThe most effective way"));
        assert!(sqli.contains("use `PreparedStatement` for the product query."));
        assert_eq!(sqli.matches("**Request**").count(), 2);
        let email = read(&listed[5].path);
        assert!(email.contains("- support@example.test\n- sales@example.test"));
        let cookie = read(&listed[4].path);
        assert!(
            cookie.contains("set:\n\n- **session**\n\nThe cookie appears"),
            "{cookie}"
        );
    }

    #[test]
    fn a_second_import_skips_what_is_known_and_adds_new_locations() {
        let dir = fsutil::test_dir("burp-reimport");
        let issues = parse(XML).unwrap();
        import(&dir, &issues).unwrap();
        let xss = findings::list(&dir).remove(0);
        let edited = read(&xss.path).replace(
            "## Impact\n",
            "## Impact\n\nSession theft on the shop, written by hand.\n",
        );
        std::fs::write(&xss.path, &edited).unwrap();

        let again = import(&dir, &issues).unwrap();
        assert_eq!(
            again,
            ImportReport {
                created: Vec::new(),
                extended: Vec::new(),
                skipped: 9,
                false_positives: 1,
            }
        );
        assert_eq!(read(&xss.path), edited, "nothing rewritten");
        assert_eq!(findings::list(&dir).len(), 7);

        let mut later = issues[2].clone();
        later.location = "/cart [coupon parameter]".into();
        later.path = "/cart".into();
        later.detail = "Found by a later scan.".into();
        let more = import(&dir, &[issues[0].clone(), later]).unwrap();
        assert_eq!(
            (more.created.len(), more.extended.as_slice(), more.skipped),
            (0, ["F-001".to_string()].as_slice(), 1)
        );
        let text = read(&xss.path);
        assert!(text.contains("Session theft on the shop, written by hand."));
        let new_section = text.find("### /cart \\[coupon parameter\\]").unwrap();
        assert!(new_section > text.find("### /account/profile").unwrap());
        assert!(new_section < text.find("## Impact").unwrap());
        assert!(text[new_section..].contains("Found by a later scan.\n"));
        assert_eq!(Document::parse(&text).list("burp_locations").len(), 3);
        let last = import(&dir, &[issues[0].clone(), issues[2].clone()]).unwrap();
        assert_eq!((last.extended.len(), last.skipped), (0, 2));
    }

    #[test]
    fn malformed_input_is_an_error_not_a_panic() {
        assert!(matches!(
            parse("not xml at all"),
            Err(OpsError::Parse { .. })
        ));
        assert!(matches!(
            parse("<?xml version=\"1.0\"?><nmaprun></nmaprun>"),
            Err(OpsError::Invalid(_))
        ));
        assert!(matches!(
            parse(&XML[..XML.len() / 2]),
            Err(OpsError::Parse { .. })
        ));
        assert!(parse("<issues/>").unwrap().is_empty());
        let bare =
            parse("<issues><issue/><issue><name>  Odd\tname </name></issue></issues>").unwrap();
        assert_eq!(bare.len(), 2);
        assert_eq!(bare[1].name, "Odd name");
        assert_eq!(bare[0].severity, Severity::Info);
        let dir = fsutil::test_dir("burp-bare");
        assert_eq!(import(&dir, &bare).unwrap().created.len(), 2);
        for cut in (0..XML.len()).step_by(211) {
            let _ = parse(&XML[..cut]);
        }
        for prolog in [
            "<!DOCTYPE issues [",
            "<!DOCTYPE issues [ <!-- ]> ",
            "<?xml version=\"1.0\"",
            "<!--",
            "<!DOCTYPE issues '",
        ] {
            assert!(parse(prolog).is_err(), "{prolog}");
        }
    }

    #[test]
    fn hostile_xml_is_refused() {
        let xxe = "<?xml version=\"1.0\"?>\n<!DOCTYPE issues [\n<!ENTITY xxe SYSTEM \"file:///etc/passwd\">\n]>\n<issues><issue><name>&xxe;</name></issue></issues>";
        assert!(matches!(parse(xxe), Err(OpsError::Invalid(m)) if m.contains("entities")));
        let laughs = format!(
            "<?xml version=\"1.0\"?><!DOCTYPE issues [<!ENTITY a \"aaaaaaaaaa\">{}]><issues><issue><name>&j;</name></issue></issues>",
            (b'b'..=b'j')
                .map(|c| {
                    let prev = (c - 1) as char;
                    format!(
                        "<!ENTITY {} \"{}\">",
                        c as char,
                        format!("&{prev};").repeat(10)
                    )
                })
                .collect::<String>()
        );
        assert!(matches!(parse(&laughs), Err(OpsError::Invalid(_))));
        assert!(matches!(
            parse("<issues><issue><name>&xxe;</name></issue></issues>"),
            Err(OpsError::Parse { .. })
        ));
        assert!(matches!(
            parse("<!DOCTYPE issues><!DOCTYPE issues><issues/>"),
            Err(OpsError::Parse { .. })
        ));
        let commented = "<?xml version=\"1.0\"?><!-- <!DOCTYPE x [<!ENTITY y \"z\">]> --><!DOCTYPE issues [<!ELEMENT issues (issue*)>]><issues/>";
        assert!(parse(commented).unwrap().is_empty());
        let in_cdata = "<issues><issue><name>Kept</name><issueDetail><![CDATA[<!DOCTYPE html><!ENTITY x \"y\"><p>shown</p>]]></issueDetail></issue></issues>";
        let parsed = parse(in_cdata).unwrap();
        assert_eq!(
            (parsed[0].name.as_str(), parsed[0].detail.as_str()),
            ("Kept", "shown")
        );
    }

    #[test]
    fn oversized_input_is_refused() {
        let huge = " ".repeat(MAX_BYTES + 1);
        assert!(matches!(parse(&huge), Err(OpsError::Invalid(m)) if m.contains("too large")));
        let many = format!("<issues>{}</issues>", "<issue/>".repeat(MAX_ISSUES + 1));
        assert!(matches!(parse(&many), Err(OpsError::Invalid(m)) if m.contains("issues")));
        let long_name = format!(
            "<issues><issue><name>{}</name><issueBackground>{}</issueBackground></issue></issues>",
            "n".repeat(10_000),
            "&lt;p&gt;text&lt;/p&gt;".repeat(20_000)
        );
        let issue = parse(&long_name).unwrap().remove(0);
        assert_eq!(issue.name.chars().count(), MAX_LINE);
        assert!(issue.background.len() <= MAX_FIELD + 8);
    }

    #[test]
    fn host_names_drop_scheme_port_and_brackets() {
        assert_eq!(
            host_name("https://admin.example.test:8443"),
            "admin.example.test"
        );
        assert_eq!(host_name("http://[2001:db8::1]:8080/x"), "2001:db8::1");
        assert_eq!(
            host_name("https://user@shop.example.test/"),
            "shop.example.test"
        );
        assert_eq!(host_name("shop.example.test"), "shop.example.test");
        assert!(looks_like_burp(XML));
        assert!(!looks_like_burp(include_str!("../tests/data/scan.xml")));
    }
}
