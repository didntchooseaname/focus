pub(crate) const TARGET_CHARS: usize = 600;
pub(crate) const MAX_CHARS: usize = 1000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chunk {
    pub start: u32,
    pub end: u32,
    pub heading: String,
    pub text: String,
}

struct Block {
    start: u32,
    end: u32,
    text: String,
    chars: usize,
}

enum Piece {
    Heading { line: u32, text: String },
    Body(Block),
}

struct Open {
    chunk: Chunk,
    chars: usize,
}

fn fence_marker(line: &str) -> Option<&'static str> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        Some("```")
    } else if trimmed.starts_with("~~~") {
        Some("~~~")
    } else {
        None
    }
}

pub(crate) fn heading_text(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    let hashes = trimmed.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return None;
    }
    Some(rest.trim().trim_end_matches('#').trim_end())
}

fn frontmatter_end(lines: &[&str]) -> usize {
    if lines.first().map(|l| l.trim_end()) != Some("---") {
        return 0;
    }
    lines
        .iter()
        .enumerate()
        .skip(1)
        .find(|(_, l)| matches!(l.trim_end(), "---" | "..."))
        .map_or(0, |(i, _)| i + 1)
}

fn push_line(block: &mut Option<Block>, number: u32, line: &str) {
    let line = line.trim_end();
    let length = line.chars().count();
    match block {
        Some(open) => {
            open.text.push('\n');
            open.text.push_str(line);
            open.end = number;
            open.chars += length + 1;
        }
        None => {
            *block = Some(Block {
                start: number,
                end: number,
                text: line.to_string(),
                chars: length,
            })
        }
    }
}

fn flush_block(block: &mut Option<Block>, out: &mut Vec<Piece>) {
    if let Some(block) = block.take()
        && !block.text.trim().is_empty()
    {
        out.push(Piece::Body(block));
    }
}

fn pieces(source: &str) -> Vec<Piece> {
    let lines: Vec<&str> = source.lines().collect();
    let mut out = Vec::new();
    let mut block: Option<Block> = None;
    let mut fence: Option<&'static str> = None;
    for (i, line) in lines.iter().enumerate().skip(frontmatter_end(&lines)) {
        let number = i as u32;
        match fence {
            None if line.trim().is_empty() => {
                flush_block(&mut block, &mut out);
                continue;
            }
            None => {
                if let Some(text) = heading_text(line) {
                    flush_block(&mut block, &mut out);
                    out.push(Piece::Heading {
                        line: number,
                        text: text.to_string(),
                    });
                    continue;
                }
                fence = fence_marker(line);
            }
            Some(marker) => {
                if fence_marker(line) == Some(marker) {
                    fence = None;
                }
            }
        }
        push_line(&mut block, number, line);
    }
    flush_block(&mut block, &mut out);
    out
}

fn windows(line: &str, max: usize) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    chars
        .chunks(max)
        .map(|part| part.iter().collect())
        .collect()
}

fn split(block: &Block) -> Vec<(u32, u32, String)> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut chars = 0;
    let mut first = block.start;
    let mut last = block.start;
    for (offset, line) in block.text.split('\n').enumerate() {
        let number = block.start + offset as u32;
        let length = line.chars().count();
        if length > MAX_CHARS {
            if chars > 0 {
                out.push((first, last, std::mem::take(&mut text)));
                chars = 0;
            }
            out.extend(
                windows(line, MAX_CHARS)
                    .into_iter()
                    .map(|part| (number, number, part)),
            );
            continue;
        }
        if chars > 0 && chars + 1 + length > MAX_CHARS {
            out.push((first, last, std::mem::take(&mut text)));
            chars = 0;
        }
        if chars == 0 {
            first = number;
        } else {
            text.push('\n');
            chars += 1;
        }
        text.push_str(line);
        chars += length;
        last = number;
    }
    if chars > 0 {
        out.push((first, last, text));
    }
    out
}

fn close(open: &mut Option<Open>, out: &mut Vec<Chunk>) {
    if let Some(open) = open.take() {
        out.push(open.chunk);
    }
}

pub(crate) fn chunks(source: &str) -> Vec<Chunk> {
    let mut out = Vec::new();
    let mut heading = String::new();
    let mut heading_line: Option<u32> = None;
    let mut current: Option<Open> = None;
    for piece in pieces(source) {
        let block = match piece {
            Piece::Heading { line, text } => {
                close(&mut current, &mut out);
                heading = text;
                heading_line = Some(line);
                continue;
            }
            Piece::Body(block) => block,
        };
        let start = heading_line.take().unwrap_or(block.start);
        if block.chars > MAX_CHARS {
            close(&mut current, &mut out);
            for (i, (first, last, text)) in split(&block).into_iter().enumerate() {
                out.push(Chunk {
                    start: if i == 0 { start } else { first },
                    end: last,
                    heading: heading.clone(),
                    text,
                });
            }
            continue;
        }
        match &mut current {
            Some(open)
                if open.chars < TARGET_CHARS && open.chars + 2 + block.chars <= MAX_CHARS =>
            {
                open.chunk.text.push_str("\n\n");
                open.chunk.text.push_str(&block.text);
                open.chunk.end = block.end;
                open.chars += 2 + block.chars;
            }
            _ => {
                close(&mut current, &mut out);
                current = Some(Open {
                    chunk: Chunk {
                        start,
                        end: block.end,
                        heading: heading.clone(),
                        text: block.text,
                    },
                    chars: block.chars,
                });
            }
        }
    }
    close(&mut current, &mut out);
    out
}

pub(crate) fn passage(title: &str, chunk: &Chunk) -> String {
    let title = title.trim();
    let heading = chunk.heading.trim();
    let mut parts = vec![title];
    if heading != title {
        parts.push(heading);
    }
    parts.push(chunk.text.trim());
    parts.retain(|part| !part.is_empty());
    parts.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn summary(chunks: &[Chunk]) -> Vec<(u32, u32, &str, &str)> {
        chunks
            .iter()
            .map(|c| (c.start, c.end, c.heading.as_str(), c.text.as_str()))
            .collect()
    }

    #[test]
    fn headings_open_a_new_chunk_that_starts_at_the_heading_line() {
        let source = "---\ntags: [a]\ntitle: x\n---\nIntro line.\n\n# Kerberos\n\nTickets are granted.\nBy the KDC.\n\n## Roasting\nAsk for a service ticket.\n";
        let chunks = chunks(source);
        assert_eq!(
            summary(&chunks),
            vec![
                (4, 4, "", "Intro line."),
                (6, 9, "Kerberos", "Tickets are granted.\nBy the KDC."),
                (11, 12, "Roasting", "Ask for a service ticket."),
            ]
        );
    }

    #[test]
    fn short_paragraphs_of_a_section_are_merged_and_long_ones_kept_apart() {
        let long = "word ".repeat(130);
        let source = format!("one\n\ntwo\n\n{long}\n\nthree\n");
        let chunks = chunks(&source);
        assert_eq!(chunks.len(), 2, "{chunks:?}");
        assert_eq!(chunks[0].text, format!("one\n\ntwo\n\n{}", long.trim_end()));
        assert_eq!((chunks[0].start, chunks[0].end), (0, 4));
        assert_eq!(chunks[1].text, "three");
        assert_eq!((chunks[1].start, chunks[1].end), (6, 6));
    }

    #[test]
    fn a_paragraph_reaching_the_target_closes_the_chunk() {
        let first = "a".repeat(TARGET_CHARS);
        let source = format!("{first}\n\nnext\n");
        let chunks = chunks(&source);
        assert_eq!(summary(&chunks)[1], (2, 2, "", "next"));
    }

    #[test]
    fn no_chunk_is_longer_than_the_bound() {
        let line = "x".repeat(90);
        let paragraph = vec![line.as_str(); 40].join("\n");
        let huge_line = "\u{4e2d}".repeat(2 * MAX_CHARS + 10);
        let source = format!("# Big\n{paragraph}\n\n{huge_line}\n");
        let chunks = chunks(&source);
        assert!(chunks.len() >= 6, "{}", chunks.len());
        for chunk in &chunks {
            assert!(
                chunk.text.chars().count() <= MAX_CHARS,
                "{}",
                chunk.text.len()
            );
            assert_eq!(chunk.heading, "Big");
            assert!(chunk.start <= chunk.end);
        }
        assert_eq!(chunks[0].start, 0, "the first part starts at the heading");
        let total: usize = chunks
            .iter()
            .filter(|c| c.start >= 42)
            .map(|c| c.text.chars().count())
            .sum();
        assert_eq!(total, 2 * MAX_CHARS + 10);
        assert!(chunks.iter().filter(|c| c.start == 42).count() == 3);
    }

    #[test]
    fn code_fences_keep_their_blank_lines_and_their_hashes() {
        let source = "```bash\n# not a heading\n\nnmap -sV 10.0.0.1\n```\nAfter.\n";
        let chunks = chunks(source);
        assert_eq!(
            summary(&chunks),
            vec![(
                0,
                5,
                "",
                "```bash\n# not a heading\n\nnmap -sV 10.0.0.1\n```\nAfter."
            )]
        );
    }

    #[test]
    fn tags_are_not_headings_and_empty_notes_have_no_chunk() {
        assert!(chunks("").is_empty());
        assert!(chunks("\n\n   \n").is_empty());
        assert!(chunks("---\na: 1\n---\n").is_empty());
        let tagged = chunks("#red-team #ad\nText.");
        assert_eq!(summary(&tagged), vec![(0, 1, "", "#red-team #ad\nText.")]);
        let closed = chunks("## Title ##\nBody");
        assert_eq!(closed[0].heading, "Title");
    }

    #[test]
    fn a_passage_carries_the_title_and_the_heading() {
        let chunk = Chunk {
            start: 0,
            end: 0,
            heading: "Roasting".into(),
            text: "Ask for a ticket.".into(),
        };
        assert_eq!(
            passage("Kerberos", &chunk),
            "Kerberos\nRoasting\nAsk for a ticket."
        );
        let same = Chunk {
            heading: "Kerberos".into(),
            ..chunk.clone()
        };
        assert_eq!(passage("Kerberos", &same), "Kerberos\nAsk for a ticket.");
        let bare = Chunk {
            heading: String::new(),
            ..chunk
        };
        assert_eq!(passage("", &bare), "Ask for a ticket.");
    }
}
