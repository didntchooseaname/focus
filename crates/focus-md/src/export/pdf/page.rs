use std::collections::HashMap;

use krilla::Document;
use krilla::action::{Action, LinkAction};
use krilla::annotation::{Annotation, LinkAnnotation, Target as LinkTarget};
use krilla::color::rgb;
use krilla::destination::{Destination, XyzDestination};
use krilla::geom::{PathBuilder, Point, Rect, Size, Transform};
use krilla::metadata::Metadata;
use krilla::num::NormalizedF32;
use krilla::outline::{Outline, OutlineNode};
use krilla::page::PageSettings;
use krilla::paint::{Fill, FillRule, LineCap, Stroke};
use krilla::surface::Surface;

use super::draw::{Area, Item, Rgb, Target};
use super::flow::Row;
use super::fonts::{Face, Fonts};
use super::text::{self, Align, Rich, Style};

#[derive(Debug, Clone, Copy)]
pub(super) struct Sheet {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) top: f32,
    pub(super) bottom: f32,
    pub(super) side: f32,
}

impl Sheet {
    pub(super) const A4: Sheet = Sheet {
        width: 595.28,
        height: 841.89,
        top: 51.0,
        bottom: 51.0,
        side: 45.35,
    };

    pub(super) fn content_width(&self) -> f32 {
        self.width - 2.0 * self.side
    }

    pub(super) fn content_height(&self) -> f32 {
        self.height - self.top - self.bottom
    }
}

pub(super) struct Placed {
    pub(super) pages: Vec<Vec<(f32, Row)>>,
    pub(super) anchors: HashMap<String, (usize, f32)>,
    pub(super) outline: Vec<(u8, String, usize, f32)>,
}

fn chain_end(rows: &[Row], start: usize) -> usize {
    let mut end = start;
    let mut k = start;
    while k < rows.len() {
        if !rows[k].spacer {
            end = k;
            if !rows[k].glue {
                break;
            }
        }
        k += 1;
    }
    end
}

struct Placer {
    room: f32,
    pages: Vec<Vec<(f32, Row)>>,
    y: f32,
    headers: HashMap<usize, Vec<Row>>,
    anchors: HashMap<String, (usize, f32)>,
    outline: Vec<(u8, String, usize, f32)>,
}

impl Placer {
    fn new_page(&mut self, next: &Row) {
        self.pages.push(Vec::new());
        self.y = 0.0;
        if let Some((table, false)) = next.table
            && let Some(header) = self.headers.get(&table).cloned()
        {
            for row in header {
                self.put(row);
            }
        }
    }

    fn put(&mut self, row: Row) {
        let page = self.pages.len() - 1;
        for anchor in &row.anchors {
            self.anchors.entry(anchor.clone()).or_insert((page, self.y));
        }
        if let Some((level, title)) = &row.outline {
            self.outline.push((*level, title.clone(), page, self.y));
        }
        if let Some((table, true)) = row.table {
            self.headers.entry(table).or_default().push(row.clone());
        }
        let height = row.height;
        if let Some(current) = self.pages.last_mut() {
            current.push((self.y, row));
        }
        self.y += height;
    }

    fn place(&mut self, row: Row) {
        if row.spacer {
            if self.y > 0.0 && self.y + row.height <= self.room {
                self.y += row.height;
            }
            return;
        }
        if self.y > 0.0 && self.y + row.height > self.room {
            self.new_page(&row);
        }
        self.put(row);
    }
}

pub(super) fn paginate(rows: Vec<Row>, room: f32) -> Placed {
    let mut placer = Placer {
        room,
        pages: vec![Vec::new()],
        y: 0.0,
        headers: HashMap::new(),
        anchors: HashMap::new(),
        outline: Vec::new(),
    };
    let mut index = 0;
    while index < rows.len() {
        if rows[index].spacer {
            placer.place(rows[index].clone());
            index += 1;
            continue;
        }
        let end = chain_end(&rows, index);
        let height: f32 = rows[index..=end].iter().map(|r| r.height).sum();
        if placer.y > 0.0 && placer.y + height > room && height <= room {
            placer.new_page(&rows[index]);
        }
        for row in &rows[index..=end] {
            placer.place(row.clone());
        }
        index = end + 1;
    }
    Placed {
        pages: placer.pages,
        anchors: placer.anchors,
        outline: placer.outline,
    }
}

fn color(c: Rgb) -> rgb::Color {
    rgb::Color::new(c.0, c.1, c.2)
}

fn fill(c: Rgb) -> Fill {
    Fill {
        paint: color(c).into(),
        opacity: NormalizedF32::ONE,
        rule: FillRule::NonZero,
    }
}

fn stroke(c: Rgb, width: f32) -> Stroke {
    Stroke {
        paint: color(c).into(),
        width,
        line_cap: LineCap::Butt,
        ..Stroke::default()
    }
}

fn rect(area: Area) -> Option<Rect> {
    Rect::from_xywh(area.x, area.y, area.w.max(0.01), area.h.max(0.01))
}

fn draw(surface: &mut Surface, fonts: &Fonts, item: &Item, dx: f32, dy: f32) {
    match item {
        Item::Glyphs(run) => {
            surface.set_stroke(None);
            surface.set_fill(Some(fill(run.color)));
            surface.draw_glyphs(
                Point::from_xy(run.x + dx, run.y + dy),
                &run.glyphs,
                fonts.pdf(run.font).clone(),
                &run.text,
                run.size,
                false,
            );
        }
        Item::Fill(area, c) => {
            let mut path = PathBuilder::new();
            if let Some(r) = rect(Area::new(area.x + dx, area.y + dy, area.w, area.h)) {
                path.push_rect(r);
            }
            if let Some(path) = path.finish() {
                surface.set_stroke(None);
                surface.set_fill(Some(fill(*c)));
                surface.draw_path(&path);
            }
        }
        Item::Outline(area, c, width) => {
            let mut path = PathBuilder::new();
            let half = width / 2.0;
            if let Some(r) = rect(Area::new(
                area.x + dx + half,
                area.y + dy + half,
                area.w - width,
                area.h - width,
            )) {
                path.push_rect(r);
            }
            if let Some(path) = path.finish() {
                surface.set_fill(None);
                surface.set_stroke(Some(stroke(*c, *width)));
                surface.draw_path(&path);
            }
        }
        Item::Line {
            from,
            to,
            width,
            color: c,
        } => {
            let mut path = PathBuilder::new();
            path.move_to(from.0 + dx, from.1 + dy);
            path.line_to(to.0 + dx, to.1 + dy);
            if let Some(path) = path.finish() {
                surface.set_fill(None);
                surface.set_stroke(Some(stroke(*c, *width)));
                surface.draw_path(&path);
            }
        }
        Item::Check(area, c) => {
            let (x, y, s) = (area.x + dx, area.y + dy, area.w);
            let mut path = PathBuilder::new();
            path.move_to(x + s * 0.25, y + s * 0.52);
            path.line_to(x + s * 0.43, y + s * 0.7);
            path.line_to(x + s * 0.76, y + s * 0.32);
            if let Some(path) = path.finish() {
                surface.set_fill(None);
                surface.set_stroke(Some(Stroke {
                    line_cap: LineCap::Round,
                    ..stroke(*c, s * 0.14)
                }));
                surface.draw_path(&path);
            }
        }
        Item::Image(area, image) => {
            if let Some(size) = Size::from_wh(area.w.max(0.01), area.h.max(0.01)) {
                surface.push_transform(&Transform::from_translate(area.x + dx, area.y + dy));
                surface.draw_image(image.clone(), size);
                surface.pop();
            }
        }
        Item::Link(..) => {}
    }
}

fn footer_rows(fonts: &Fonts, title: &str, number: usize, count: usize, width: f32) -> Vec<Item> {
    let style = Style::new(
        Face::TEXT,
        8.0,
        10.0,
        Rgb::hex(crate::export::style::LIGHT.ink_3),
    );
    let mut items = Vec::new();
    let mut counter = Rich::new(style.clone());
    counter.push(&format!("{number} / {count}"), &style);
    let numbers = text::layout(fonts, &counter, width, Align::End, false);
    let used = numbers.first().map_or(0.0, |l| l.width);
    items.extend(numbers.into_iter().flat_map(|l| l.items));
    if !title.is_empty() {
        let mut name = Rich::new(style.clone());
        name.push(title, &style);
        let room = (width - used - 24.0).max(10.0);
        if let Some(line) = text::layout(fonts, &name, room, Align::Start, false)
            .into_iter()
            .next()
        {
            let shift = if text::starts_rtl(title, false) {
                -(room - line.width)
            } else {
                0.0
            };
            items.extend(line.items.into_iter().map(|i| i.moved(shift, 0.0)));
        }
    }
    items
}

fn outline_nodes(entries: &[(u8, String, usize, f32)], sheet: Sheet) -> Vec<OutlineNode> {
    let mut nodes = Vec::new();
    let mut index = 0;
    while index < entries.len() {
        let (level, title, page, y) = &entries[index];
        let end = entries[index + 1..]
            .iter()
            .position(|(l, ..)| l <= level)
            .map_or(entries.len(), |o| index + 1 + o);
        let mut node = OutlineNode::new(
            title.clone(),
            XyzDestination::new(*page, Point::from_xy(sheet.side, sheet.top + y)),
        );
        for child in outline_nodes(&entries[index + 1..end], sheet) {
            node.push_child(child);
        }
        nodes.push(node);
        index = end;
    }
    nodes
}

pub(super) struct Emit<'a> {
    pub(super) fonts: &'a Fonts<'a>,
    pub(super) sheet: Sheet,
    pub(super) title: &'a str,
    pub(super) lang: &'a str,
}

impl Emit<'_> {
    pub(super) fn document(&self, placed: &Placed) -> anyhow::Result<Vec<u8>> {
        let sheet = self.sheet;
        let mut document = Document::new();
        let count = placed.pages.len();
        for (number, rows) in placed.pages.iter().enumerate() {
            let settings = PageSettings::from_wh(sheet.width, sheet.height)
                .ok_or_else(|| anyhow::anyhow!("invalid page size"))?;
            let mut page = document.start_page_with(settings);
            let mut links = Vec::new();
            {
                let mut surface = page.surface();
                for (y, row) in rows {
                    let dy = sheet.top + y;
                    for item in &row.items {
                        if let Item::Link(area, target) = item {
                            links.push((
                                Area::new(area.x + sheet.side, area.y + dy, area.w, area.h),
                                target.clone(),
                            ));
                        } else {
                            draw(&mut surface, self.fonts, item, sheet.side, dy);
                        }
                    }
                }
                let footer = footer_rows(
                    self.fonts,
                    self.title,
                    number + 1,
                    count,
                    sheet.content_width(),
                );
                let baseline = sheet.height - sheet.bottom / 2.0;
                for item in &footer {
                    draw(&mut surface, self.fonts, item, sheet.side, baseline - 8.0);
                }
                surface.finish();
            }
            for (area, target) in links {
                let destination = match target.as_ref() {
                    Target::Uri(uri) => {
                        LinkTarget::Action(Action::Link(LinkAction::new(uri.clone())))
                    }
                    Target::Anchor(anchor) => match placed.anchors.get(anchor) {
                        Some((page, y)) => LinkTarget::Destination(Destination::Xyz(
                            XyzDestination::new(*page, Point::from_xy(sheet.side, sheet.top + y)),
                        )),
                        None => continue,
                    },
                };
                if let Some(r) = rect(area) {
                    page.add_annotation(Annotation::new_link(
                        LinkAnnotation::new(r, destination),
                        None,
                    ));
                }
            }
            page.finish();
        }
        let mut outline = Outline::new();
        for node in outline_nodes(&placed.outline, sheet) {
            outline.push_child(node);
        }
        document.set_outline(outline);
        document.set_metadata(
            Metadata::new()
                .title(self.title.to_string())
                .language(self.lang.to_string())
                .creator("Focus".to_string()),
        );
        document
            .finish()
            .map_err(|error| anyhow::anyhow!("writing the PDF: {error:?}"))
    }
}
