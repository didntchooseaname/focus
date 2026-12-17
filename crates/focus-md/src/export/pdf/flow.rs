use std::collections::HashMap;
use std::rc::Rc;

use super::draw::{Area, Item, Rgb, Target};
use super::fonts::{Face, Family, Fonts};
use super::media;
use super::text::{self, Align, Picture, Rich, Style, starts_rtl};
use crate::export::render::{
    code_language, collect_languages, is_url, leading_text, parse_properties, select_anchor, slug,
};
use crate::export::style::LIGHT;
use crate::export::{CodeColors, HtmlOptions, Resolver};
use crate::highlight::{self, Token};
use crate::{
    Align as Column, Block, BlockKind, Directive, Document, Image, Inline, InlineKind, Link,
    LinkKind, ListItem, ParseOptions, Tab, callout_kind, is_safe_url, mermaid, parse, plain_text,
};

const MAX_EMBED_DEPTH: usize = 3;
const BODY: f32 = 11.0;
const BODY_LEADING: f32 = 17.0;
const SMALL: f32 = 9.75;
const SMALL_LEADING: f32 = 15.0;
const LABEL: f32 = 8.6;
const CODE: f32 = 9.75;
const CODE_LEADING: f32 = 15.75;
const INDENT: f32 = 18.0;
const BOX_PAD_X: f32 = 12.0;
const BOX_PAD_Y: f32 = 9.0;
const RULE: f32 = 0.75;
const GLUE_FRACTION: f32 = 0.4;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub(super) ink: Rgb,
    pub(super) ink_body: Rgb,
    pub(super) ink_2: Rgb,
    pub(super) ink_3: Rgb,
    pub(super) ink_4: Rgb,
    pub(super) line: Rgb,
    pub(super) line_2: Rgb,
    pub(super) bg_2: Rgb,
    pub(super) card_2: Rgb,
    pub(super) btn: Rgb,
    pub(super) btn_ink: Rgb,
    pub(super) ok: Rgb,
    pub(super) warn: Rgb,
    pub(super) danger: Rgb,
    pub(super) soft: [Rgb; 4],
}

impl Palette {
    pub(super) fn light() -> Palette {
        let t = &LIGHT;
        Palette {
            ink: Rgb::hex(t.ink),
            ink_body: Rgb::hex(t.ink_body),
            ink_2: Rgb::hex(t.ink_2),
            ink_3: Rgb::hex(t.ink_3),
            ink_4: Rgb::hex(t.ink_4),
            line: Rgb::hex(t.line),
            line_2: Rgb::hex(t.line_2),
            bg_2: Rgb::hex(t.bg_2),
            card_2: Rgb::hex(t.card_2),
            btn: Rgb::hex(t.btn),
            btn_ink: Rgb::hex(t.btn_ink),
            ok: Rgb::hex(t.ok),
            warn: Rgb::hex(t.warn),
            danger: Rgb::hex(t.danger),
            soft: t.soft.map(Rgb::hex),
        }
    }
}

#[derive(Clone, Default)]
pub(super) struct Row {
    pub(super) height: f32,
    pub(super) items: Vec<Item>,
    pub(super) glue: bool,
    pub(super) spacer: bool,
    pub(super) anchors: Vec<String>,
    pub(super) outline: Option<(u8, String)>,
    pub(super) table: Option<(usize, bool)>,
    pub(super) baseline: Option<f32>,
}

impl Row {
    fn gap(height: f32) -> Row {
        Row {
            height,
            spacer: true,
            ..Row::default()
        }
    }

    fn fixed(height: f32) -> Row {
        Row {
            height,
            ..Row::default()
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Frame {
    pub(super) left: f32,
    pub(super) right: f32,
    pub(super) rtl: bool,
}

impl Frame {
    fn width(&self) -> f32 {
        (self.right - self.left).max(1.0)
    }

    fn inset(self, start: f32, end: f32) -> Frame {
        let (left, right) = if self.rtl { (end, start) } else { (start, end) };
        Frame {
            left: self.left + left,
            right: (self.right - right).max(self.left + left + 1.0),
            rtl: self.rtl,
        }
    }

    fn facing(self, rtl: bool) -> Frame {
        Frame { rtl, ..self }
    }

    fn place(&self, width: f32) -> f32 {
        if self.rtl {
            self.right - width
        } else {
            self.left
        }
    }
}

#[derive(Clone, Copy)]
struct Ctx {
    color: Rgb,
    size: f32,
    leading: f32,
    rtl: bool,
    depth: usize,
    strike: bool,
}

pub(super) struct Writer<'w> {
    fonts: &'w Fonts<'w>,
    resolver: &'w dyn Resolver,
    options: &'w HtmlOptions,
    pub(super) palette: Palette,
    page_height: f32,
    images: bool,
    heading_ids: HashMap<String, usize>,
    footnotes: Vec<String>,
    embed_stack: Vec<String>,
    hints: Vec<String>,
    tables: usize,
    anchors: Vec<String>,
}

fn space(rows: &mut Vec<Row>, height: f32) {
    if height <= 0.0 {
        return;
    }
    match rows.last_mut() {
        Some(last) if last.spacer => last.height = last.height.max(height),
        _ => rows.push(Row::gap(height)),
    }
}

fn trim(mut rows: Vec<Row>) -> Vec<Row> {
    while rows.last().is_some_and(|r| r.spacer) {
        rows.pop();
    }
    let lead = rows.iter().take_while(|r| r.spacer).count();
    rows.drain(..lead);
    rows
}

fn glue_all(rows: &mut [Row]) {
    let count = rows.len();
    for row in rows.iter_mut().take(count.saturating_sub(1)) {
        row.glue = true;
    }
}

fn total(rows: &[Row]) -> f32 {
    rows.iter().map(|r| r.height).sum()
}

fn underlay(rows: &mut [Row], paint: impl Fn(usize, usize, &Row) -> Vec<Item>) {
    let count = rows.len();
    for (index, row) in rows.iter_mut().enumerate() {
        let mut items = paint(index, count, row);
        items.append(&mut row.items);
        row.items = items;
    }
}

fn boxed(rows: &mut [Row], frame: Frame, fill: Option<Rgb>, border: Rgb, bar: Option<Rgb>) {
    underlay(rows, |index, count, row| {
        let mut items = Vec::new();
        let h = row.height;
        if let Some(fill) = fill {
            items.push(Item::Fill(
                Area::new(frame.left, 0.0, frame.width(), h),
                fill,
            ));
        }
        let half = RULE / 2.0;
        for x in [frame.left + half, frame.right - half] {
            items.push(Item::Line {
                from: (x, 0.0),
                to: (x, h),
                width: RULE,
                color: border,
            });
        }
        if index == 0 {
            items.push(Item::Line {
                from: (frame.left, half),
                to: (frame.right, half),
                width: RULE,
                color: border,
            });
        }
        if index + 1 == count {
            items.push(Item::Line {
                from: (frame.left, h - half),
                to: (frame.right, h - half),
                width: RULE,
                color: border,
            });
        }
        if let Some(bar) = bar {
            items.push(Item::Fill(Area::new(frame.place(1.5), 0.0, 1.5, h), bar));
        }
        items
    });
}

fn rule_beside(rows: &mut [Row], frame: Frame, color: Rgb) {
    let x = if frame.rtl {
        frame.right - 0.75
    } else {
        frame.left + 0.75
    };
    underlay(rows, |_, _, row| {
        vec![Item::Line {
            from: (x, 0.0),
            to: (x, row.height),
            width: 1.5,
            color,
        }]
    });
}

fn keep_short(rows: &mut [Row], page_height: f32) {
    if total(rows) <= page_height * GLUE_FRACTION {
        glue_all(rows);
    } else {
        let count = rows.len();
        for index in [0, 1, count.saturating_sub(3), count.saturating_sub(2)] {
            if index + 1 < count {
                rows[index].glue = true;
            }
        }
    }
}

impl<'w> Writer<'w> {
    pub(super) fn new(
        fonts: &'w Fonts<'w>,
        resolver: &'w dyn Resolver,
        options: &'w HtmlOptions,
        page_height: f32,
        images: bool,
    ) -> Writer<'w> {
        Writer {
            fonts,
            resolver,
            options,
            palette: Palette::light(),
            page_height,
            images,
            heading_ids: HashMap::new(),
            footnotes: Vec::new(),
            embed_stack: Vec::new(),
            hints: Vec::new(),
            tables: 0,
            anchors: Vec::new(),
        }
    }

    fn page_rtl(&self) -> bool {
        self.options.lang.to_lowercase().starts_with("ar")
    }

    fn body_ctx(&self) -> Ctx {
        Ctx {
            color: self.palette.ink_body,
            size: BODY,
            leading: BODY_LEADING,
            rtl: self.page_rtl(),
            depth: 0,
            strike: false,
        }
    }

    pub(super) fn document(&mut self, source: &str, width: f32) -> Vec<Row> {
        let doc = parse(source, &ParseOptions::default());
        collect_languages(&doc.blocks, &mut self.hints);
        let ctx = self.body_ctx();
        let frame = Frame {
            left: 0.0,
            right: width,
            rtl: ctx.rtl,
        };
        let mut rows = Vec::new();
        let title = self.options.title.trim().to_string();
        let repeats = matches!(doc.blocks.first().map(|b| &b.kind), Some(BlockKind::Heading { level: 1, id, .. }) if id.trim().eq_ignore_ascii_case(&title));
        if !title.is_empty() && !repeats {
            let style = Style::new(
                Face {
                    family: Family::Display,
                    bold: true,
                    italic: false,
                },
                25.5,
                30.0,
                self.palette.ink,
            );
            let mut rich = Rich::new(style.clone());
            rich.push(&title, &style);
            let mut lines = self.lines(&rich, frame, Align::Start, ctx.rtl);
            glue_all(&mut lines);
            rows.extend(lines);
            space(&mut rows, 12.0);
        }
        if let Some(front) = &doc.frontmatter {
            rows.extend(self.properties(&front.raw, frame, &ctx));
        }
        let body = self.blocks(&doc.blocks, frame, &ctx);
        rows.extend(body);
        rows.extend(self.footnote_section(&doc, frame, &ctx));
        trim(rows)
    }

    fn lines(&self, rich: &Rich, frame: Frame, align: Align, rtl: bool) -> Vec<Row> {
        text::layout(self.fonts, rich, frame.width(), align, rtl)
            .into_iter()
            .map(|line| Row {
                height: line.height,
                items: line
                    .items
                    .into_iter()
                    .map(|item| item.moved(frame.left, 0.0))
                    .collect(),
                baseline: Some(line.baseline),
                ..Row::default()
            })
            .collect()
    }

    fn paragraph(&mut self, rich: &Rich, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let mut rows = self.lines(rich, frame, Align::Start, ctx.rtl);
        let count = rows.len();
        if count <= 3 {
            glue_all(&mut rows);
        } else {
            rows[0].glue = true;
            rows[count - 2].glue = true;
        }
        self.attach_anchors(&mut rows);
        rows
    }

    fn attach_anchors(&mut self, rows: &mut [Row]) {
        if let Some(first) = rows.iter_mut().find(|r| !r.spacer) {
            first.anchors.append(&mut self.anchors);
        }
    }

    fn style(&self, ctx: &Ctx) -> Style {
        let mut style = Style::new(Face::TEXT, ctx.size, ctx.leading, ctx.color);
        style.strike = ctx.strike;
        style
    }

    fn rich(&mut self, inlines: &[Inline], style: &Style) -> Rich {
        let mut rich = Rich::new(style.clone());
        self.inlines(&mut rich, inlines, style);
        rich
    }

    fn inlines(&mut self, rich: &mut Rich, inlines: &[Inline], style: &Style) {
        for inline in inlines {
            match &inline.kind {
                InlineKind::Text(t) => rich.push(t, style),
                InlineKind::Code(code) | InlineKind::Math(code) => {
                    rich.push(code, &self.code_span(style))
                }
                InlineKind::Strong(children) => {
                    let mut strong = style.clone();
                    strong.face = strong.face.bold();
                    self.inlines(rich, children, &strong);
                }
                InlineKind::Emphasis(children) => {
                    let mut italic = style.clone();
                    italic.face = italic.face.italic();
                    self.inlines(rich, children, &italic);
                }
                InlineKind::Strike(children) => {
                    let mut struck = style.clone();
                    struck.strike = true;
                    self.inlines(rich, children, &struck);
                }
                InlineKind::Highlight(children) => {
                    let mut marked = style.clone();
                    marked.background = Some(self.palette.ink_2);
                    marked.color = self.palette.btn_ink;
                    marked.pad = 1.5;
                    self.inlines(rich, children, &marked);
                }
                InlineKind::Link(link) => self.link(rich, link, style),
                InlineKind::Image(image) => match self.picture(image, f32::MAX) {
                    Some(picture) => rich.push_picture(picture, style),
                    None => rich.push(&image_label(image), style),
                },
                InlineKind::Tag(tag) => {
                    let mut tagged = style.clone();
                    tagged.size = style.size.min(SMALL);
                    tagged.color = self.palette.ink_2;
                    tagged.background = Some(self.palette.card_2);
                    tagged.pad = 3.0;
                    rich.push(&format!("#{tag}"), &tagged);
                }
                InlineKind::FootnoteRef(label) => {
                    let number = match self.footnotes.iter().position(|l| l == label) {
                        Some(i) => i + 1,
                        None => {
                            self.footnotes.push(label.clone());
                            self.footnotes.len()
                        }
                    };
                    let mut sup = style.clone();
                    sup.size = style.size * 0.72;
                    sup.rise = style.size * 0.35;
                    sup.color = self.palette.ink_3;
                    sup.link = Some(Rc::new(Target::Anchor(format!("fn-{number}"))));
                    rich.push(&number.to_string(), &sup);
                }
                InlineKind::BlockId(id) => self.anchors.push(format!("blk-{id}")),
                InlineKind::SoftBreak => rich.push(" ", style),
                InlineKind::HardBreak => rich.push_break(),
                InlineKind::Html(raw) => rich.push(&crate::html::plain(raw), style),
            }
        }
    }

    fn code_span(&self, style: &Style) -> Style {
        let mut code = style.clone();
        code.face = Face {
            family: Family::Mono,
            ..style.face
        };
        code.size = style.size * 0.88;
        code.background = Some(self.palette.card_2);
        code.pad = 3.0;
        code
    }

    fn link_target(&self, link: &Link) -> Option<Target> {
        let anchor_id = |a: &str| match a.strip_prefix('^') {
            Some(block) => format!("blk-{block}"),
            None => slug(a),
        };
        match link.kind {
            LinkKind::Auto => {
                is_safe_url(&link.target, false).then(|| Target::Uri(link.target.clone()))
            }
            LinkKind::Markdown if is_url(&link.target) => {
                is_safe_url(&link.target, false).then(|| Target::Uri(link.target.clone()))
            }
            LinkKind::Markdown | LinkKind::Wiki if link.target.is_empty() => {
                link.anchor.as_deref().map(|a| Target::Anchor(anchor_id(a)))
            }
            LinkKind::Markdown | LinkKind::Wiki => None,
        }
    }

    fn link(&mut self, rich: &mut Rich, link: &Link, style: &Style) {
        let mut linked = style.clone();
        match self.link_target(link) {
            Some(target) => {
                linked.color = self.palette.ink;
                linked.underline = Some(self.palette.ink_3);
                linked.link = Some(Rc::new(target));
            }
            None => {
                linked.underline = Some(self.palette.line_2);
            }
        }
        if link.children.is_empty() {
            rich.push(&link.target, &linked);
        } else {
            self.inlines(rich, &link.children, &linked);
        }
    }

    fn picture(&self, image: &Image, room: f32) -> Option<Picture> {
        if !self.images {
            return None;
        }
        let loaded = media::load(self.resolver, &image.src)?;
        let (px_w, px_h) = loaded.size;
        let mut width = image
            .width
            .map_or(px_w * 0.75, |w| w as f32 * 0.75)
            .max(1.0);
        let mut height = match (image.width, image.height) {
            (_, Some(h)) => h as f32 * 0.75,
            (Some(_), None) => width * px_h / px_w.max(1.0),
            (None, None) => px_h * 0.75,
        }
        .max(1.0);
        let limit_h = self.page_height * 0.9;
        let scale = (room / width).min(limit_h / height).min(1.0);
        width *= scale;
        height *= scale;
        Some(Picture {
            image: loaded.image,
            width,
            height,
        })
    }

    fn blocks(&mut self, blocks: &[Block], frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let mut rows = Vec::new();
        for block in blocks {
            let (before, after) = margins(&block.kind);
            space(&mut rows, before);
            let mut produced = self.block(block, frame, ctx);
            self.attach_anchors(&mut produced);
            rows.append(&mut produced);
            space(&mut rows, after);
        }
        rows
    }

    fn block(&mut self, block: &Block, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        match &block.kind {
            BlockKind::Heading {
                level, id, inlines, ..
            } => self.heading(*level, id, inlines, frame, ctx),
            BlockKind::Paragraph(inlines) => {
                let style = self.style(ctx);
                let rich = self.rich(inlines, &style);
                if rich.is_blank() {
                    return Vec::new();
                }
                self.paragraph(&rich, frame, ctx)
            }
            BlockKind::List {
                ordered,
                start,
                tight,
                items,
            } => {
                let rtl = starts_rtl(&leading_text(std::slice::from_ref(block)), ctx.rtl);
                self.list(*ordered, *start, *tight, items, frame.facing(rtl), ctx)
            }
            BlockKind::CodeBlock { lang, code, .. } => self.code(lang, code, frame),
            BlockKind::Mermaid { source } => self.diagram(source, frame),
            BlockKind::Math { tex } => self.preformatted(tex, None, frame),
            BlockKind::Quote(blocks) => {
                let rtl = starts_rtl(&leading_text(blocks), ctx.rtl);
                let frame = frame.facing(rtl);
                let inner = Ctx {
                    color: self.palette.ink_2,
                    rtl,
                    ..*ctx
                };
                let mut rows = trim(self.blocks(blocks, frame.inset(12.0, 0.0), &inner));
                rule_beside(&mut rows, frame, self.palette.line_2);
                rows
            }
            BlockKind::Callout {
                kind,
                title,
                blocks,
                ..
            } => self.callout(kind, title, blocks, frame, ctx),
            BlockKind::Table {
                align, head, rows, ..
            } => {
                let rtl = starts_rtl(&leading_text(std::slice::from_ref(block)), ctx.rtl);
                self.table(align, head, rows, frame.facing(rtl), ctx)
            }
            BlockKind::Embed { target, anchor } => {
                self.embed(target, anchor.as_deref(), frame, ctx)
            }
            BlockKind::Image(image) => self.image_block(image, frame, ctx),
            BlockKind::Rule => {
                let mut row = Row::fixed(RULE);
                row.items.push(Item::Line {
                    from: (frame.left, RULE / 2.0),
                    to: (frame.right, RULE / 2.0),
                    width: RULE,
                    color: self.palette.line,
                });
                vec![row]
            }
            BlockKind::Html(raw) => {
                let plain = crate::html::plain(raw);
                if plain.is_empty() {
                    return Vec::new();
                }
                let style = self.style(ctx);
                let mut rich = Rich::new(style.clone());
                rich.push(&plain, &style);
                self.paragraph(&rich, frame, ctx)
            }
            BlockKind::Details {
                summary, blocks, ..
            } => {
                let title = plain_text(summary);
                self.panel(&title, None, blocks, frame, ctx)
            }
            BlockKind::Tabs { tabs, .. } => self.tabs(tabs, frame, ctx),
            BlockKind::Directive(directive) => self.directive(directive, frame, ctx),
        }
    }

    fn heading(
        &mut self,
        level: u8,
        id: &str,
        inlines: &[Inline],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        let mut slug_id = slug(id);
        let count = self.heading_ids.entry(slug_id.clone()).or_insert(0);
        if *count > 0 {
            slug_id = format!("{slug_id}-{count}");
        }
        *count += 1;
        let (family, size, leading) = match level {
            1 => (Family::Display, 19.5, 24.0),
            2 => (Family::Display, 15.0, 21.0),
            3 => (Family::Text, 12.4, 18.0),
            _ => (Family::Text, 10.9, 16.5),
        };
        let color = if level >= 5 {
            self.palette.ink_2
        } else {
            self.palette.ink
        };
        let style = Style::new(
            Face {
                family,
                bold: true,
                italic: false,
            },
            size,
            leading,
            color,
        );
        let rich = self.rich(inlines, &style);
        let rtl = starts_rtl(&rich.text, ctx.rtl);
        let mut rows = Vec::new();
        if level == 2 {
            let mut border = Row::fixed(9.0);
            border.items.push(Item::Line {
                from: (frame.left, RULE / 2.0),
                to: (frame.right, RULE / 2.0),
                width: RULE,
                color: self.palette.line,
            });
            rows.push(border);
        }
        rows.extend(self.lines(&rich, frame, Align::Start, rtl));
        for row in &mut rows {
            row.glue = true;
        }
        if let Some(first) = rows.first_mut() {
            first.anchors.push(slug_id);
            first.outline = Some((level, plain_text(inlines)));
        }
        rows
    }

    fn list(
        &mut self,
        ordered: bool,
        start: u64,
        tight: bool,
        items: &[ListItem],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                space(&mut rows, 1.5);
            }
            let done = matches!(item.task, Some('x' | 'X'));
            let inner = Ctx {
                depth: ctx.depth + 1,
                color: if done { self.palette.ink_3 } else { ctx.color },
                strike: ctx.strike || done,
                ..*ctx
            };
            let body_frame = match item.task {
                Some(_) => frame.inset(16.5, 0.0),
                None => frame.inset(INDENT, 0.0),
            };
            let mut body = trim(self.item_blocks(&item.blocks, tight, body_frame, &inner));
            if body.is_empty() {
                body.push(Row {
                    height: ctx.leading,
                    baseline: Some(self.baseline_of(ctx)),
                    ..Row::default()
                });
            }
            let marker = match item.task {
                Some(state) => self.checkbox(state, frame, body.iter().find(|r| !r.spacer), ctx),
                None => {
                    let label = if ordered {
                        format!("{}.", start.saturating_add(index as u64))
                    } else {
                        ["\u{2022}", "\u{25e6}", "\u{25aa}"][ctx.depth % 3].to_string()
                    };
                    self.marker(&label, body_frame, body.iter().find(|r| !r.spacer), ctx)
                }
            };
            if let Some(first) = body.iter_mut().find(|r| !r.spacer) {
                first.items.extend(marker);
            }
            rows.extend(body);
        }
        rows
    }

    fn baseline_of(&self, ctx: &Ctx) -> f32 {
        let metrics = self.fonts.metrics(Face::TEXT);
        let content = (metrics.ascent + metrics.descent) * ctx.size;
        (ctx.leading - content) / 2.0 + metrics.ascent * ctx.size
    }

    fn marker(&self, label: &str, body: Frame, first: Option<&Row>, ctx: &Ctx) -> Vec<Item> {
        let style = Style::new(Face::TEXT, ctx.size, ctx.leading, ctx.color);
        let mut rich = Rich::new(style.clone());
        rich.push(label, &style);
        let Some(line) = text::layout(self.fonts, &rich, 1000.0, Align::Start, false)
            .into_iter()
            .next()
        else {
            return Vec::new();
        };
        let baseline = first
            .and_then(|r| r.baseline)
            .unwrap_or_else(|| self.baseline_of(ctx));
        let gap = 6.0;
        let x = if body.rtl {
            body.right + gap
        } else {
            body.left - gap - line.width
        };
        line.items
            .into_iter()
            .map(|item| item.moved(x, baseline - line.baseline))
            .collect()
    }

    fn checkbox(&self, state: char, frame: Frame, first: Option<&Row>, ctx: &Ctx) -> Vec<Item> {
        let side = 10.5;
        let baseline = first
            .and_then(|r| r.baseline)
            .unwrap_or_else(|| self.baseline_of(ctx));
        let area = Area::new(frame.place(side), baseline - side + 1.0, side, side);
        match state {
            'x' | 'X' => vec![
                Item::Fill(area, self.palette.btn),
                Item::Check(area, self.palette.btn_ink),
            ],
            ' ' => vec![Item::Outline(area, self.palette.line_2, RULE)],
            other => {
                let style = Style::new(Face::MONO, 7.5, 10.0, self.palette.ink_3);
                let mut rich = Rich::new(style.clone());
                rich.push(&other.to_string(), &style);
                let mut items = vec![Item::Outline(area, self.palette.line_2, RULE)];
                if let Some(line) = text::layout(self.fonts, &rich, 100.0, Align::Start, false)
                    .into_iter()
                    .next()
                {
                    let dx = area.x + (side - line.width) / 2.0;
                    let dy = area.y + (side - line.height) / 2.0;
                    items.extend(line.items.into_iter().map(|i| i.moved(dx, dy)));
                }
                items
            }
        }
    }

    fn item_blocks(&mut self, blocks: &[Block], tight: bool, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let mut rows = Vec::new();
        for block in blocks {
            let (before, after) = match &block.kind {
                BlockKind::Paragraph(_) if tight => (0.0, 0.0),
                BlockKind::Paragraph(_) => (0.0, 4.5),
                BlockKind::List { .. } => (1.5, 3.0),
                other => margins(other),
            };
            space(&mut rows, before);
            let mut produced = self.block(block, frame, ctx);
            self.attach_anchors(&mut produced);
            rows.append(&mut produced);
            space(&mut rows, after);
        }
        rows
    }

    fn token_style(&self, token: Token, base: &Style) -> Style {
        let p = &self.palette;
        let soft = self.options.code_colors == CodeColors::Soft;
        let pick = |soft_color: Rgb, mono: Rgb| if soft { soft_color } else { mono };
        let mut style = base.clone();
        match token {
            Token::Keyword | Token::Heading => {
                style.color = p.ink;
                style.face = style.face.bold();
            }
            Token::Function => style.color = pick(p.soft[0], p.ink),
            Token::Type | Token::Tag => {
                style.color = pick(p.soft[1], p.ink);
                if !soft {
                    style.face = style.face.bold();
                }
            }
            Token::String => style.color = pick(p.soft[2], p.ink_2),
            Token::Number | Token::Constant => style.color = pick(p.soft[3], p.ink),
            Token::Variable | Token::Property | Token::Flag | Token::Attribute => {
                style.color = p.ink_body
            }
            Token::Operator | Token::Punctuation => style.color = p.ink_3,
            Token::Comment => {
                style.color = p.ink_3;
                style.face = style.face.italic();
            }
            Token::Prompt => style.color = p.ink_4,
            Token::Inserted => style.color = p.ok,
            Token::Deleted => style.color = p.danger,
        }
        style
    }

    fn code_rows(&self, code: &str, lang: Option<&'static str>, frame: Frame) -> Vec<Row> {
        let base = Style::new(Face::MONO, CODE, CODE_LEADING, self.palette.ink_body);
        let spans = lang
            .map(|id| highlight::highlight(code, id))
            .unwrap_or_default();
        let mut rows = Vec::new();
        let mut offset = 0;
        for line in code.split('\n') {
            let range = offset..offset + line.len();
            offset = range.end + 1;
            let mut rich = Rich::new(base.clone());
            let mut at = range.start;
            for span in spans
                .iter()
                .filter(|s| s.range.start < range.end && s.range.end > range.start)
            {
                let lo = span.range.start.max(range.start);
                let hi = span.range.end.min(range.end);
                if lo > at {
                    rich.push(&code[at..lo], &base);
                }
                if hi > lo.max(at) {
                    rich.push(&code[lo.max(at)..hi], &self.token_style(span.token, &base));
                }
                at = at.max(hi);
            }
            if at < range.end {
                rich.push(&code[at..range.end], &base);
            }
            let produced = self.lines(&rich, frame, Align::Start, false);
            if produced.is_empty() {
                rows.push(Row::fixed(CODE_LEADING));
            } else {
                rows.extend(produced);
            }
        }
        rows
    }

    fn header_row(&self, label: &str, detail: Option<&str>, frame: Frame) -> Row {
        let style = Style::new(Face::MONO, LABEL, 12.0, self.palette.ink_3);
        let mut rich = Rich::new(style.clone());
        rich.push(label, &style);
        if let Some(detail) = detail {
            let mut quiet = style.clone();
            quiet.color = self.palette.ink_4;
            rich.push("  ", &style);
            rich.push(detail, &quiet);
        }
        let inner = frame.inset(BOX_PAD_X, BOX_PAD_X);
        let mut row = Row::fixed(21.0);
        if let Some(line) = text::layout(self.fonts, &rich, inner.width(), Align::Start, false)
            .into_iter()
            .next()
        {
            let dy = (21.0 - line.height) / 2.0;
            row.items.extend(
                line.items
                    .into_iter()
                    .map(|item| item.moved(inner.left, dy)),
            );
        }
        row.items.push(Item::Line {
            from: (frame.left, 21.0 - RULE / 2.0),
            to: (frame.right, 21.0 - RULE / 2.0),
            width: RULE,
            color: self.palette.line,
        });
        row.glue = true;
        row
    }

    fn code(&mut self, lang: &str, code: &str, frame: Frame) -> Vec<Row> {
        let frame = frame.facing(false);
        let expanded = code.trim_end_matches('\n').replace('\t', "    ");
        let (shown, id, detected) = code_language(lang, &expanded, &self.hints);
        let mut rows = Vec::new();
        if let Some(shown) = &shown {
            let detail = detected.then(|| self.options.labels.detected.clone());
            rows.push(self.header_row(shown, detail.as_deref(), frame));
        }
        rows.push(Row::fixed(BOX_PAD_Y));
        rows.extend(self.code_rows(&expanded, id, frame.inset(BOX_PAD_X, BOX_PAD_X)));
        rows.push(Row::fixed(BOX_PAD_Y));
        boxed(
            &mut rows,
            frame,
            Some(self.palette.bg_2),
            self.palette.line,
            None,
        );
        keep_short(&mut rows, self.page_height);
        rows
    }

    fn preformatted(&mut self, body: &str, header: Option<&str>, frame: Frame) -> Vec<Row> {
        let frame = frame.facing(false);
        let mut rows = Vec::new();
        if let Some(header) = header {
            rows.push(self.header_row(header, None, frame));
        }
        rows.push(Row::fixed(BOX_PAD_Y));
        rows.extend(self.code_rows(body.trim_end(), None, frame.inset(BOX_PAD_X, BOX_PAD_X)));
        rows.push(Row::fixed(BOX_PAD_Y));
        boxed(
            &mut rows,
            frame,
            Some(self.palette.bg_2),
            self.palette.line,
            None,
        );
        keep_short(&mut rows, self.page_height);
        rows
    }

    fn diagram(&mut self, source: &str, frame: Frame) -> Vec<Row> {
        if !self.options.render_mermaid || !self.images {
            return self.code("", source, frame);
        }
        let drawn = mermaid::render_svg(source, &mermaid::Theme::light())
            .ok()
            .and_then(|svg| media::diagram(&svg).map(|picture| (svg, picture)));
        let Some((svg, picture)) = drawn else {
            return self.code("", source, frame);
        };
        let frame = frame.facing(false);
        let room = frame.width() - 2.0 * BOX_PAD_X;
        let scale = (room / picture.width)
            .min(self.page_height * 0.8 / picture.height)
            .min(1.0);
        let (w, h) = (picture.width * scale, picture.height * scale);
        let x = frame.left + (frame.width() - w) / 2.0;
        let mut row = Row::fixed(h + 2.0 * BOX_PAD_Y);
        row.items.push(Item::Image(
            Area::new(x, BOX_PAD_Y, w, h),
            picture.image.clone(),
        ));
        let factor = w / svg.width.max(1.0);
        for link in svg.links.iter().filter(|l| l.external) {
            if is_safe_url(&link.target, false) {
                row.items.push(Item::Link(
                    Area::new(
                        x + link.x * factor,
                        BOX_PAD_Y + link.y * factor,
                        link.width * factor,
                        link.height * factor,
                    ),
                    Rc::new(Target::Uri(link.target.clone())),
                ));
            }
        }
        let mut rows = vec![
            self.header_row(&self.options.labels.diagram, Some(&svg.diagram), frame),
            row,
        ];
        boxed(&mut rows, frame, None, self.palette.line, None);
        glue_all(&mut rows);
        rows
    }

    fn callout(
        &mut self,
        kind: &str,
        title: &[Inline],
        blocks: &[Block],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        let (family, _) = callout_kind(kind);
        let bar = match family {
            "danger" | "failure" | "bug" => self.palette.danger,
            "warning" => self.palette.warn,
            "success" | "tip" => self.palette.ok,
            _ => self.palette.ink_2,
        };
        let style = Style::new(Face::TEXT.bold(), SMALL, SMALL_LEADING, self.palette.ink);
        let heading = if title.is_empty() {
            let mut rich = Rich::new(style.clone());
            rich.push(&self.options.labels.callout_title(kind), &style);
            rich
        } else {
            self.rich(title, &style)
        };
        self.panel_with(heading, Some(bar), blocks, frame, ctx)
    }

    fn panel(
        &mut self,
        title: &str,
        bar: Option<Rgb>,
        blocks: &[Block],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        let style = Style::new(Face::TEXT.bold(), SMALL, SMALL_LEADING, self.palette.ink);
        let mut rich = Rich::new(style.clone());
        rich.push(title, &style);
        self.panel_with(rich, bar, blocks, frame, ctx)
    }

    fn panel_with(
        &mut self,
        heading: Rich,
        bar: Option<Rgb>,
        blocks: &[Block],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        let rtl = if heading.is_blank() {
            starts_rtl(&leading_text(blocks), ctx.rtl)
        } else {
            starts_rtl(&heading.text, ctx.rtl)
        };
        let frame = frame.facing(rtl);
        let inner = frame.inset(BOX_PAD_X, BOX_PAD_X);
        let inner_ctx = Ctx { rtl, ..*ctx };
        let mut rows = vec![Row::fixed(4.5)];
        let mut title = self.lines(&heading, inner, Align::Start, rtl);
        glue_all(&mut title);
        if let Some(last) = title.last_mut() {
            last.glue = true;
        }
        rows.extend(title);
        let content = trim(self.blocks(blocks, inner, &inner_ctx));
        if !content.is_empty() {
            rows.push(Row::fixed(4.5));
            rows.extend(content);
        }
        rows.push(Row::fixed(BOX_PAD_Y));
        boxed(
            &mut rows,
            frame,
            Some(self.palette.bg_2),
            self.palette.line,
            bar,
        );
        keep_short(&mut rows, self.page_height);
        rows
    }

    fn tabs(&mut self, tabs: &[Tab], frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let mut rows = Vec::new();
        for (index, tab) in tabs.iter().enumerate() {
            if index > 0 {
                space(&mut rows, 9.0);
            }
            rows.extend(self.panel(&tab.title, None, &tab.blocks, frame, ctx));
        }
        rows
    }

    fn table(
        &mut self,
        align: &[Column],
        head: &[Vec<Inline>],
        body: &[Vec<Vec<Inline>>],
        frame: Frame,
        ctx: &Ctx,
    ) -> Vec<Row> {
        self.tables += 1;
        let id = self.tables;
        let columns = body
            .iter()
            .map(Vec::len)
            .chain([head.len()])
            .max()
            .unwrap_or(0);
        if columns == 0 {
            return Vec::new();
        }
        let head_style = Style::new(Face::TEXT.bold(), LABEL, 12.0, self.palette.ink_3);
        let body_style = self.style(ctx);
        let empty: Vec<Inline> = Vec::new();
        let mut grid: Vec<Vec<Rich>> = Vec::new();
        let row_of = |this: &mut Self, cells: &[Vec<Inline>], style: &Style| {
            (0..columns)
                .map(|c| this.rich(cells.get(c).unwrap_or(&empty), style))
                .collect::<Vec<_>>()
        };
        let has_head = head.iter().any(|c| !c.is_empty());
        if has_head {
            grid.push(row_of(self, head, &head_style));
        }
        for cells in body {
            grid.push(row_of(self, cells, &body_style));
        }
        let pad_x = 9.0;
        let pad_y = 6.0;
        let mut min = vec![0.0f32; columns];
        let mut max = vec![0.0f32; columns];
        for cells in &grid {
            for (c, rich) in cells.iter().enumerate() {
                let (word, line) = text::natural_widths(self.fonts, rich);
                min[c] = min[c].max(word + 2.0 * pad_x);
                max[c] = max[c].max(line + 2.0 * pad_x);
            }
        }
        let widths = column_widths(&min, &max, frame.width());
        let mut rows = Vec::new();
        for (r, cells) in grid.iter().enumerate() {
            let is_head = has_head && r == 0;
            let mut laid = Vec::new();
            let mut height: f32 = 0.0;
            let mut x = 0.0;
            for (c, rich) in cells.iter().enumerate() {
                let w = widths[c];
                let left = if frame.rtl {
                    frame.right - x - w
                } else {
                    frame.left + x
                };
                x += w;
                let cell_align = match align.get(c) {
                    Some(Column::Center) => Align::Center,
                    Some(Column::Left) if frame.rtl => Align::End,
                    Some(Column::Right) if !frame.rtl => Align::End,
                    _ => Align::Start,
                };
                let lines = text::layout(
                    self.fonts,
                    rich,
                    (w - 2.0 * pad_x).max(1.0),
                    cell_align,
                    starts_rtl(&rich.text, frame.rtl),
                );
                let mut y = pad_y;
                for line in lines {
                    laid.extend(
                        line.items
                            .into_iter()
                            .map(|item| item.moved(left + pad_x, y)),
                    );
                    y += line.height;
                }
                height = height.max(y + pad_y);
            }
            let mut row = Row::fixed(height.max(2.0 * pad_y + ctx.leading));
            row.items = laid;
            row.items.push(Item::Line {
                from: (frame.left, row.height - RULE / 2.0),
                to: (frame.right, row.height - RULE / 2.0),
                width: RULE,
                color: if is_head {
                    self.palette.line_2
                } else {
                    self.palette.line
                },
            });
            row.table = Some((id, is_head));
            row.glue = is_head;
            rows.push(row);
        }
        if total(&rows) <= self.page_height * GLUE_FRACTION {
            glue_all(&mut rows);
        }
        rows
    }

    fn image_block(&mut self, image: &Image, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let Some(picture) = self.picture(image, frame.width()) else {
            let mut style = self.style(ctx);
            style.color = self.palette.ink_3;
            style.face = style.face.italic();
            if is_url(&image.src) && is_safe_url(&image.src, false) {
                style.link = Some(Rc::new(Target::Uri(image.src.clone())));
                style.underline = Some(self.palette.ink_3);
            }
            let mut rich = Rich::new(style.clone());
            rich.push(&image_label(image), &style);
            return self.paragraph(&rich, frame, ctx);
        };
        let x = frame.place(picture.width);
        let area = Area::new(x, 0.0, picture.width, picture.height);
        let mut row = Row::fixed(picture.height);
        row.items.push(Item::Image(area, picture.image));
        row.items.push(Item::Outline(area, self.palette.line, RULE));
        let mut rows = vec![row];
        if let Some(caption) = image.caption.as_deref().filter(|c| !c.trim().is_empty()) {
            rows[0].glue = true;
            rows.push(Row::gap(4.5));
            let style = Style::new(Face::TEXT, 9.4, 13.5, self.palette.ink_3);
            let mut rich = Rich::new(style.clone());
            rich.push(caption, &style);
            let rtl = starts_rtl(caption, ctx.rtl);
            let mut lines = self.lines(&rich, frame, Align::Start, rtl);
            glue_all(&mut lines);
            rows.extend(lines);
        }
        rows
    }

    fn embed(&mut self, target: &str, anchor: Option<&str>, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let style = Style::new(Face::TEXT.bold(), SMALL, SMALL_LEADING, self.palette.ink);
        let content = if self.embed_stack.len() < MAX_EMBED_DEPTH
            && !self.embed_stack.iter().any(|t| t == target)
        {
            self.resolver.embed(target)
        } else {
            None
        };
        let mut title_style = style.clone();
        if content.is_none() {
            title_style.color = self.palette.ink_3;
        }
        let mut rich = Rich::new(title_style.clone());
        rich.push(target, &title_style);
        let rtl = starts_rtl(target, ctx.rtl);
        let frame = frame.facing(rtl);
        let inner = frame.inset(12.0, 0.0);
        let mut rows = self.lines(&rich, inner, Align::Start, rtl);
        glue_all(&mut rows);
        if let Some(content) = content {
            let doc = parse(&content, &ParseOptions::default());
            let blocks = match anchor {
                Some(a) => select_anchor(&doc.blocks, a),
                None => doc.blocks.clone(),
            };
            if let Some(last) = rows.last_mut() {
                last.glue = true;
            }
            rows.push(Row::gap(6.0));
            self.embed_stack.push(target.to_string());
            let inner_ctx = Ctx { rtl, ..*ctx };
            rows.extend(trim(self.blocks(&blocks, inner, &inner_ctx)));
            self.embed_stack.pop();
        }
        let mut rows = trim(rows);
        rule_beside(&mut rows, frame, self.palette.line_2);
        rows
    }

    fn directive(&mut self, directive: &Directive, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let mut style = self.style(ctx);
        let shown = match directive {
            Directive::Ref { path } => {
                let name = path.split('#').next().unwrap_or(path);
                let target = name.strip_suffix(".md").unwrap_or(name);
                target.rsplit('/').next().unwrap_or(target).to_string()
            }
            Directive::Include { path } => {
                let content = if self.embed_stack.is_empty() {
                    self.resolver.include(path)
                } else {
                    None
                };
                if let Some(content) = content {
                    let doc = parse(&content, &ParseOptions::default());
                    self.embed_stack.push(format!("include:{path}"));
                    let rows = trim(self.blocks(&doc.blocks, frame, ctx));
                    self.embed_stack.pop();
                    return rows;
                }
                style.color = self.palette.ink_3;
                format!("include {path}")
            }
            Directive::Other { name, text } => {
                style.color = self.palette.ink_3;
                format!("{name} {text}").trim().to_string()
            }
        };
        let mut rich = Rich::new(style.clone());
        rich.push(&shown, &style);
        self.paragraph(&rich, frame, ctx)
    }

    fn properties(&mut self, raw: &str, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        let props = parse_properties(raw);
        if props.is_empty() {
            return Vec::new();
        }
        let label = Style::new(Face::TEXT.bold(), LABEL, 12.0, self.palette.ink_3);
        let mut heading = Rich::new(label.clone());
        heading.push(&self.options.labels.properties, &label);
        let mut rows = self.lines(&heading, frame, Align::Start, ctx.rtl);
        glue_all(&mut rows);
        if let Some(last) = rows.last_mut() {
            last.glue = true;
        }
        rows.push(Row::gap(6.0));
        let mut key = Style::new(Face::TEXT, 9.4, 19.0, self.palette.ink_3);
        key.background = Some(self.palette.card_2);
        key.pad = 4.5;
        let mut value = key.clone();
        value.color = self.palette.ink_2;
        let mut rich = Rich::new(key.clone());
        let mut first = true;
        for (name, values) in props {
            let is_tags = name == "tags" || name == "tag";
            for entry in values {
                if !first {
                    rich.push("  ", &Style::new(Face::TEXT, 9.4, 19.0, self.palette.ink_3));
                }
                first = false;
                if is_tags {
                    rich.push(&format!("#{}", entry.trim_start_matches('#')), &value);
                } else {
                    rich.push(&format!("{name}\u{a0}"), &key);
                    rich.push(&entry.replace(' ', "\u{a0}"), &value);
                }
            }
        }
        rows.extend(self.lines(&rich, frame, Align::Start, ctx.rtl));
        rows.push(Row::gap(18.0));
        rows
    }

    fn footnote_section(&mut self, doc: &Document, frame: Frame, ctx: &Ctx) -> Vec<Row> {
        if self.footnotes.is_empty() {
            return Vec::new();
        }
        let mut rows = vec![Row::gap(30.0)];
        let mut border = Row::fixed(9.0);
        border.items.push(Item::Line {
            from: (frame.left, RULE / 2.0),
            to: (frame.right, RULE / 2.0),
            width: RULE,
            color: self.palette.line,
        });
        border.glue = true;
        rows.push(border);
        let small = Ctx {
            color: self.palette.ink_2,
            size: SMALL,
            leading: SMALL_LEADING,
            ..*ctx
        };
        let mut index = 0;
        while index < self.footnotes.len() {
            let label = self.footnotes[index].clone();
            index += 1;
            let Some(note) = doc.footnotes.iter().find(|f| f.label == label) else {
                continue;
            };
            let body_frame = frame.inset(15.0, 0.0);
            let mut body = trim(self.item_blocks(&note.blocks, true, body_frame, &small));
            if body.is_empty() {
                continue;
            }
            let marker = self.marker(
                &format!("{index}."),
                body_frame,
                body.iter().find(|r| !r.spacer),
                &small,
            );
            if let Some(first) = body.iter_mut().find(|r| !r.spacer) {
                first.items.extend(marker);
                first.anchors.push(format!("fn-{index}"));
            }
            space(&mut rows, 3.0);
            rows.extend(body);
        }
        rows
    }
}

fn image_label(image: &Image) -> String {
    let alt = image.alt.trim();
    if alt.is_empty() {
        image.src.clone()
    } else {
        alt.to_string()
    }
}

fn margins(kind: &BlockKind) -> (f32, f32) {
    match kind {
        BlockKind::Heading { level: 1, .. } => (30.0, 9.0),
        BlockKind::Heading { level: 2, .. } => (24.0, 6.0),
        BlockKind::Heading { .. } => (18.0, 4.5),
        BlockKind::Paragraph(_)
        | BlockKind::Html(_)
        | BlockKind::Directive(_)
        | BlockKind::List { .. } => (0.0, 9.0),
        BlockKind::Rule => (18.0, 18.0),
        _ => (12.0, 12.0),
    }
}

pub(super) fn column_widths(min: &[f32], max: &[f32], room: f32) -> Vec<f32> {
    let total_min: f32 = min.iter().sum();
    let total_max: f32 = max.iter().sum();
    if total_min >= room {
        let cap = room / min.len().max(1) as f32;
        let flexible: f32 = min.iter().filter(|w| **w > cap).sum();
        let fixed: f32 = min.iter().filter(|w| **w <= cap).sum();
        let share = ((room - fixed) / flexible.max(1.0)).clamp(0.0, 1.0);
        return min
            .iter()
            .map(|w| if *w > cap { w * share } else { *w })
            .collect();
    }
    let widths: Vec<f32> = if total_max <= room {
        max.to_vec()
    } else {
        let ratio = (room - total_min) / (total_max - total_min).max(1.0);
        min.iter()
            .zip(max)
            .map(|(lo, hi)| lo + (hi - lo) * ratio)
            .collect()
    };
    let sum: f32 = widths.iter().sum();
    if sum <= 0.0 {
        return vec![room / widths.len().max(1) as f32; widths.len()];
    }
    widths.iter().map(|w| w * room / sum).collect()
}
