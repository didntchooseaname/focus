struct Heading {
    level: usize,
    title: String,
}

fn heading(line: &str) -> Option<Heading> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let trimmed = &line[indent..];
    let level = trimmed.chars().take_while(|c| *c == '#').count();
    if level == 0 || level > 6 {
        return None;
    }
    let rest = &trimmed[level..];
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    let title = rest.trim().trim_end_matches('#').trim().to_string();
    Some(Heading { level, title })
}

fn fence(line: &str) -> Option<(char, usize)> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let first = trimmed.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let count = trimmed.chars().take_while(|c| *c == first).count();
    (count >= 3).then_some((first, count))
}

fn body_start(text: &str) -> usize {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return 0;
    };
    let mut offset = text.len() - rest.len();
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        if matches!(line.trim_end_matches(['\r', '\n']), "---" | "...") {
            return offset;
        }
    }
    0
}

pub fn section_end(text: &str, title: &str) -> Option<usize> {
    let mut offset = body_start(text);
    let mut open_fence: Option<(char, usize)> = None;
    let mut section: Option<(usize, usize)> = None;
    for line in text[offset..].split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let content = line.trim_end_matches(['\r', '\n']);
        let end = start + content.len();
        if let Some((mark, count)) = open_fence {
            if fence(content).is_some_and(|(m, c)| m == mark && c >= count)
                && content.trim().chars().all(|c| c == mark)
            {
                open_fence = None;
            }
            if let Some((_, last)) = section.as_mut() {
                *last = end;
            }
            continue;
        }
        if let Some(found) = fence(content) {
            open_fence = Some(found);
            if let Some((_, last)) = section.as_mut() {
                *last = end;
            }
            continue;
        }
        match (heading(content), section.as_mut()) {
            (Some(h), None) if h.title.eq_ignore_ascii_case(title) => {
                section = Some((h.level, end));
            }
            (Some(h), Some((level, _))) if h.level <= *level => break,
            (_, Some((_, last))) if !content.trim().is_empty() => *last = end,
            _ => {}
        }
    }
    section.map(|(_, last)| last)
}

pub fn insert_in_section(text: &str, title: &str, block: &str) -> Option<String> {
    let at = section_end(text, title)?;
    let gap = if text.contains("\r\n") {
        "\r\n\r\n"
    } else {
        "\n\n"
    };
    Some(format!("{}{gap}{block}{}", &text[..at], &text[at..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTE: &str = "---\nid: F-001\ntitle: Evidence in front\n---\n# Weak password\n\n## Description\n\nText.\n\n## Evidence\n\nFirst capture.\n\n```\n## Not a heading\n```\n\n### Detail\n\nMore.\n\n## Impact\n\nBad.\n";

    #[test]
    fn the_evidence_section_ends_before_the_next_section() {
        let out = insert_in_section(NOTE, "Evidence", "![[shot.png]]").unwrap();
        assert!(
            out.contains("### Detail\n\nMore.\n\n![[shot.png]]\n\n## Impact\n\nBad.\n"),
            "{out}"
        );
        assert!(out.starts_with("---\nid: F-001\ntitle: Evidence in front\n---\n"));
        let empty = "# T\n\n## Evidence\n\n## Impact\n";
        assert_eq!(
            insert_in_section(empty, "evidence", "X").unwrap(),
            "# T\n\n## Evidence\n\nX\n\n## Impact\n"
        );
        assert_eq!(
            insert_in_section("## Evidence\n\nlast", "Evidence", "X").unwrap(),
            "## Evidence\n\nlast\n\nX"
        );
        assert_eq!(
            insert_in_section("# T\n\n## Impact\n", "Evidence", "X"),
            None
        );
        assert_eq!(
            insert_in_section("```\n## Evidence\n```\n", "Evidence", "X"),
            None
        );
        let crlf = "## Evidence\r\n\r\nOne.\r\n\r\n## Impact\r\n";
        assert_eq!(
            insert_in_section(crlf, "Evidence", "X").unwrap(),
            "## Evidence\r\n\r\nOne.\r\n\r\nX\r\n\r\n## Impact\r\n"
        );
    }
}
