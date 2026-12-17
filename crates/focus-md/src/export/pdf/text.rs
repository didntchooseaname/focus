use std::ops::Range;
use std::rc::Rc;

use krilla::image::Image;
use krilla::text::KrillaGlyph;
use unicode_bidi::{BidiInfo, Level};
use unicode_linebreak::{BreakOpportunity, linebreaks};

use super::draw::{Area, Item, Rgb, Run, Target};
use super::fonts::{Face, Fonts};
use crate::export::render::is_rtl_char;

pub(super) const OBJECT: char = '\u{fffc}';
const SLACK: f32 = 0.01;

#[derive(Clone)]
pub(super) struct Style {
    pub(super) face: Face,
    pub(super) size: f32,
    pub(super) leading: f32,
    pub(super) color: Rgb,
    pub(super) background: Option<Rgb>,
    pub(super) pad: f32,
    pub(super) link: Option<Rc<Target>>,
    pub(super) underline: Option<Rgb>,
    pub(super) strike: bool,
    pub(super) rise: f32,
}

impl Style {
    pub(super) fn new(face: Face, size: f32, leading: f32, color: Rgb) -> Style {
        Style {
            face,
            size,
            leading,
            color,
            background: None,
            pad: 0.0,
            link: None,
            underline: None,
            strike: false,
            rise: 0.0,
        }
    }
}

#[derive(Clone)]
pub(super) struct Picture {
    pub(super) image: Image,
    pub(super) width: f32,
    pub(super) height: f32,
}

#[derive(Clone)]
pub(super) struct Rich {
    pub(super) text: String,
    spans: Vec<(Range<usize>, Style)>,
    pictures: Vec<(usize, Picture)>,
    base: Style,
}

impl Rich {
    pub(super) fn new(base: Style) -> Rich {
        Rich {
            text: String::new(),
            spans: Vec::new(),
            pictures: Vec::new(),
            base,
        }
    }

    pub(super) fn push(&mut self, text: &str, style: &Style) {
        if text.is_empty() {
            return;
        }
        let start = self.text.len();
        self.text.extend(
            text.chars()
                .map(|c| if c == '\t' || c == '\r' { ' ' } else { c })
                .filter(|c| *c != OBJECT),
        );
        self.spans.push((start..self.text.len(), style.clone()));
    }

    pub(super) fn push_break(&mut self) {
        let style = self
            .spans
            .last()
            .map_or_else(|| self.base.clone(), |(_, s)| s.clone());
        let start = self.text.len();
        self.text.push('\n');
        self.spans.push((start..self.text.len(), style));
    }

    pub(super) fn push_picture(&mut self, picture: Picture, style: &Style) {
        let start = self.text.len();
        self.text.push(OBJECT);
        self.spans.push((start..self.text.len(), style.clone()));
        self.pictures.push((start, picture));
    }

    pub(super) fn is_blank(&self) -> bool {
        self.pictures.is_empty() && self.text.trim().is_empty()
    }

    fn style_at(&self, at: usize) -> &Style {
        self.spans
            .iter()
            .find(|(range, _)| range.contains(&at))
            .or(self.spans.last())
            .map_or(&self.base, |(_, s)| s)
    }

    fn picture_at(&self, at: usize) -> Option<&Picture> {
        self.pictures
            .iter()
            .find(|(pos, _)| *pos == at)
            .map(|(_, p)| p)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Align {
    Start,
    Center,
    End,
}

pub(super) struct Line {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) baseline: f32,
    pub(super) items: Vec<Item>,
}

enum Kind {
    Glyphs {
        font: usize,
        glyphs: Vec<KrillaGlyph>,
    },
    Picture,
    Newline,
}

struct Piece {
    range: Range<usize>,
    span: usize,
    kind: Kind,
}

struct Fragment {
    x: f32,
    width: f32,
    span: usize,
    pad_before: f32,
    kind: FragmentKind,
}

enum FragmentKind {
    Glyphs {
        font: usize,
        glyphs: Vec<KrillaGlyph>,
    },
    Picture(Picture),
}

fn strong_level(text: &str, default_rtl: bool) -> Level {
    let rtl = text
        .chars()
        .find(|c| c.is_alphabetic())
        .map_or(default_rtl, is_rtl_char);
    if rtl { Level::rtl() } else { Level::ltr() }
}

pub(super) fn starts_rtl(text: &str, default_rtl: bool) -> bool {
    strong_level(text, default_rtl).is_rtl()
}

fn itemize(fonts: &Fonts, rich: &Rich, bidi: &BidiInfo) -> Vec<Piece> {
    let text = &rich.text;
    let mut pieces = Vec::new();
    for (span, (range, style)) in rich.spans.iter().enumerate() {
        let mut current: Option<(usize, usize, Level)> = None;
        let flush =
            |current: &mut Option<(usize, usize, Level)>, end: usize, pieces: &mut Vec<Piece>| {
                if let Some((start, font, level)) = current.take()
                    && start < end
                {
                    pieces.push(Piece {
                        range: start..end,
                        span,
                        kind: Kind::Glyphs {
                            font,
                            glyphs: fonts.shape(font, text, start..end, level.is_rtl()),
                        },
                    });
                }
            };
        for (offset, c) in text[range.clone()].char_indices() {
            let at = range.start + offset;
            if c == '\n' || c == OBJECT {
                flush(&mut current, at, &mut pieces);
                pieces.push(Piece {
                    range: at..at + c.len_utf8(),
                    span,
                    kind: if c == '\n' {
                        Kind::Newline
                    } else {
                        Kind::Picture
                    },
                });
                continue;
            }
            let level = bidi.levels[at];
            let font = match current {
                Some((_, font, l)) if l == level && fonts.keeps(font, c) => font,
                _ => fonts.font_for(style.face, c),
            };
            match current {
                Some((_, f, l)) if f == font && l == level => {}
                Some(_) => {
                    flush(&mut current, at, &mut pieces);
                    current = Some((at, font, level));
                }
                None => current = Some((at, font, level)),
            }
        }
        flush(&mut current, range.end, &mut pieces);
    }
    pieces
}

struct Measure {
    prefix: Vec<f32>,
    starts: Vec<bool>,
}

impl Measure {
    fn new(rich: &Rich, pieces: &[Piece]) -> Measure {
        let len = rich.text.len();
        let mut advance = vec![0.0f32; len + 1];
        let mut starts = vec![false; len + 1];
        starts[len] = true;
        for piece in pieces {
            let style = &rich.spans[piece.span].1;
            match &piece.kind {
                Kind::Glyphs { glyphs, .. } => {
                    for glyph in glyphs {
                        advance[glyph.text_range.start] += glyph.x_advance * style.size;
                        starts[glyph.text_range.start] = true;
                    }
                }
                Kind::Picture => {
                    advance[piece.range.start] +=
                        rich.picture_at(piece.range.start).map_or(0.0, |p| p.width);
                    starts[piece.range.start] = true;
                }
                Kind::Newline => starts[piece.range.start] = true,
            }
        }
        for (range, style) in &rich.spans {
            if style.pad > 0.0 && !range.is_empty() {
                advance[range.start] += style.pad;
                let last = (range.start..range.end)
                    .rev()
                    .find(|i| starts[*i])
                    .unwrap_or(range.start);
                advance[last] += style.pad;
            }
        }
        let mut prefix = Vec::with_capacity(len + 2);
        prefix.push(0.0);
        let mut sum = 0.0;
        for a in &advance {
            sum += a;
            prefix.push(sum);
        }
        Measure { prefix, starts }
    }

    fn width(&self, range: Range<usize>) -> f32 {
        if range.end <= range.start {
            return 0.0;
        }
        self.prefix[range.end] - self.prefix[range.start]
    }

    fn fit(&self, start: usize, end: usize, room: f32) -> usize {
        let mut best = None;
        for at in start + 1..=end {
            if !self.starts[at] {
                continue;
            }
            if self.width(start..at) <= room + SLACK {
                best = Some(at);
            } else {
                break;
            }
        }
        best.unwrap_or_else(|| (start + 1..=end).find(|at| self.starts[*at]).unwrap_or(end))
    }
}

fn trim_end(text: &str, start: usize, mut end: usize) -> usize {
    while end > start {
        match text[..end].chars().next_back() {
            Some(c) if c.is_whitespace() && c != '\u{a0}' => end -= c.len_utf8(),
            _ => break,
        }
    }
    end
}

fn break_lines(text: &str, measure: &Measure, room: f32) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut candidate: Option<usize> = None;
    for (pos, opportunity) in linebreaks(text) {
        loop {
            let end = trim_end(text, start, pos);
            if measure.width(start..end) <= room + SLACK || end <= start {
                break;
            }
            if let Some(at) = candidate.take()
                && at > start
            {
                lines.push(start..at);
                start = at;
                continue;
            }
            let cut = measure.fit(start, end, room);
            lines.push(start..cut);
            start = cut;
        }
        if opportunity == BreakOpportunity::Mandatory {
            lines.push(start..pos);
            start = pos;
            candidate = None;
        } else {
            candidate = Some(pos);
        }
    }
    if start < text.len() {
        lines.push(start..text.len());
    }
    lines
}

fn text_box(fonts: &Fonts, style: &Style) -> (f32, f32) {
    let metrics = fonts.metrics(style.face);
    let content = (metrics.ascent + metrics.descent) * style.size;
    let half = (style.leading - content) / 2.0;
    (
        half + metrics.ascent * style.size,
        half + metrics.descent * style.size,
    )
}

pub(super) fn layout(
    fonts: &Fonts,
    rich: &Rich,
    width: f32,
    align: Align,
    default_rtl: bool,
) -> Vec<Line> {
    if rich.text.is_empty() {
        return Vec::new();
    }
    let level = strong_level(&rich.text, default_rtl);
    let bidi = BidiInfo::new(&rich.text, Some(level));
    let pieces = itemize(fonts, rich, &bidi);
    let measure = Measure::new(rich, &pieces);
    let shared: Rc<str> = Rc::from(rich.text.as_str());
    break_lines(&rich.text, &measure, width.max(1.0))
        .into_iter()
        .map(|range| {
            let end = trim_end(&rich.text, range.start, range.end);
            assemble(
                fonts,
                rich,
                &bidi,
                &pieces,
                range.start..end,
                width,
                align,
                &shared,
            )
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn assemble(
    fonts: &Fonts,
    rich: &Rich,
    bidi: &BidiInfo,
    pieces: &[Piece],
    range: Range<usize>,
    width: f32,
    align: Align,
    shared: &Rc<str>,
) -> Line {
    let paragraph = bidi
        .paragraphs
        .iter()
        .find(|p| p.range.start <= range.start && range.start < p.range.end)
        .or(bidi.paragraphs.last());
    let rtl = paragraph.is_some_and(|p| p.level.is_rtl());
    let mut fragments = Vec::new();
    let mut x = 0.0;
    if let (Some(paragraph), false) = (paragraph, range.is_empty()) {
        let (_, runs) = bidi.visual_runs(paragraph, range.clone());
        for run in runs {
            let run_rtl = bidi.levels[run.start].is_rtl();
            let mut inside: Vec<&Piece> = pieces
                .iter()
                .filter(|p| p.range.start < run.end && p.range.end > run.start)
                .collect();
            if run_rtl {
                inside.reverse();
            }
            for piece in inside {
                let lo = piece.range.start.max(run.start);
                let hi = piece.range.end.min(run.end);
                let (span_range, style) = &rich.spans[piece.span];
                let pad_before = if style.pad > 0.0
                    && (lo == span_range.start && !run_rtl || hi == span_range.end && run_rtl)
                {
                    style.pad
                } else {
                    0.0
                };
                let pad_after = if style.pad > 0.0
                    && (hi == span_range.end && !run_rtl || lo == span_range.start && run_rtl)
                {
                    style.pad
                } else {
                    0.0
                };
                let kind = match &piece.kind {
                    Kind::Newline => continue,
                    Kind::Picture => match rich.picture_at(piece.range.start) {
                        Some(picture) => FragmentKind::Picture(picture.clone()),
                        None => continue,
                    },
                    Kind::Glyphs { font, glyphs } => FragmentKind::Glyphs {
                        font: *font,
                        glyphs: glyphs
                            .iter()
                            .filter(|g| (lo..hi).contains(&g.text_range.start))
                            .cloned()
                            .collect(),
                    },
                };
                let inner = match &kind {
                    FragmentKind::Glyphs { glyphs, .. } => {
                        glyphs.iter().map(|g| g.x_advance * style.size).sum()
                    }
                    FragmentKind::Picture(picture) => picture.width,
                };
                let total = pad_before + inner + pad_after;
                fragments.push(Fragment {
                    x,
                    width: total,
                    span: piece.span,
                    pad_before,
                    kind,
                });
                x += total;
            }
        }
    }
    let mut top: f32 = 0.0;
    let mut bottom: f32 = 0.0;
    let mut measured = |style: &Style| {
        let (above, below) = text_box(fonts, style);
        top = top.max(above);
        bottom = bottom.max(below);
    };
    measured(rich.style_at(range.start));
    for fragment in &fragments {
        measured(&rich.spans[fragment.span].1);
    }
    for fragment in &fragments {
        if let FragmentKind::Picture(picture) = &fragment.kind {
            top = top.max(picture.height);
        }
    }
    let baseline = top;
    let offset = match (align, rtl) {
        (Align::Start, false) | (Align::End, true) => 0.0,
        (Align::Center, _) => ((width - x) / 2.0).max(0.0),
        (Align::Start, true) | (Align::End, false) => (width - x).max(0.0),
    };
    let mut items = Vec::new();
    for fragment in fragments {
        let style = &rich.spans[fragment.span].1;
        let metrics = fonts.metrics(style.face);
        let left = offset + fragment.x;
        if let Some(background) = style.background {
            items.push(Item::Fill(
                Area::new(
                    left,
                    baseline - metrics.ascent * style.size - 1.0,
                    fragment.width,
                    (metrics.ascent + metrics.descent) * style.size + 2.0,
                ),
                background,
            ));
        }
        match fragment.kind {
            FragmentKind::Glyphs { font, glyphs } => {
                if glyphs.is_empty() {
                    continue;
                }
                items.push(Item::Glyphs(Run {
                    x: left + fragment.pad_before,
                    y: baseline - style.rise,
                    font,
                    size: style.size,
                    color: style.color,
                    glyphs,
                    text: shared.clone(),
                }));
            }
            FragmentKind::Picture(picture) => items.push(Item::Image(
                Area::new(
                    left,
                    baseline - picture.height,
                    picture.width,
                    picture.height,
                ),
                picture.image,
            )),
        }
        if let Some(color) = style.underline {
            let y = baseline + style.size * 0.16;
            items.push(Item::Line {
                from: (left, y),
                to: (left + fragment.width, y),
                width: 0.6,
                color,
            });
        }
        if style.strike {
            let y = baseline - style.size * 0.3;
            items.push(Item::Line {
                from: (left, y),
                to: (left + fragment.width, y),
                width: 0.7,
                color: style.color,
            });
        }
        if let Some(target) = &style.link {
            items.push(Item::Link(
                Area::new(
                    left,
                    baseline - metrics.ascent * style.size,
                    fragment.width,
                    (metrics.ascent + metrics.descent) * style.size,
                ),
                target.clone(),
            ));
        }
    }
    Line {
        width: x,
        height: baseline + bottom,
        baseline,
        items,
    }
}

pub(super) fn natural_widths(fonts: &Fonts, rich: &Rich) -> (f32, f32) {
    if rich.text.is_empty() {
        return (0.0, 0.0);
    }
    let text = &rich.text;
    let bidi = BidiInfo::new(text, Some(strong_level(text, false)));
    let pieces = itemize(fonts, rich, &bidi);
    let measure = Measure::new(rich, &pieces);
    let (mut word, mut line) = (0.0f32, 0.0f32);
    let (mut segment_start, mut line_start) = (0, 0);
    for (pos, opportunity) in linebreaks(text) {
        word = word.max(measure.width(segment_start..trim_end(text, segment_start, pos)));
        segment_start = pos;
        if opportunity == BreakOpportunity::Mandatory {
            line = line.max(measure.width(line_start..trim_end(text, line_start, pos)));
            line_start = pos;
        }
    }
    (word, line)
}
