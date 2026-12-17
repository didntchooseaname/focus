use std::rc::Rc;

use krilla::image::Image;
use krilla::text::KrillaGlyph;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Rgb(pub(super) u8, pub(super) u8, pub(super) u8);

impl Rgb {
    pub(super) fn hex(code: &str) -> Rgb {
        let digits = code.trim_start_matches('#');
        let channel = |at: usize| {
            digits
                .get(at..at + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .unwrap_or(0)
        };
        Rgb(channel(0), channel(2), channel(4))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Area {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

impl Area {
    pub(super) fn new(x: f32, y: f32, w: f32, h: f32) -> Area {
        Area { x, y, w, h }
    }

    fn moved(self, dx: f32, dy: f32) -> Area {
        Area {
            x: self.x + dx,
            y: self.y + dy,
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Target {
    Uri(String),
    Anchor(String),
}

#[derive(Clone)]
pub(super) struct Run {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) font: usize,
    pub(super) size: f32,
    pub(super) color: Rgb,
    pub(super) glyphs: Vec<KrillaGlyph>,
    pub(super) text: Rc<str>,
}

#[derive(Clone)]
pub(super) enum Item {
    Glyphs(Run),
    Fill(Area, Rgb),
    Outline(Area, Rgb, f32),
    Line {
        from: (f32, f32),
        to: (f32, f32),
        width: f32,
        color: Rgb,
    },
    Check(Area, Rgb),
    Image(Area, Image),
    Link(Area, Rc<Target>),
}

impl Item {
    pub(super) fn moved(self, dx: f32, dy: f32) -> Item {
        match self {
            Item::Glyphs(run) => Item::Glyphs(Run {
                x: run.x + dx,
                y: run.y + dy,
                ..run
            }),
            Item::Fill(area, color) => Item::Fill(area.moved(dx, dy), color),
            Item::Outline(area, color, width) => Item::Outline(area.moved(dx, dy), color, width),
            Item::Line {
                from,
                to,
                width,
                color,
            } => Item::Line {
                from: (from.0 + dx, from.1 + dy),
                to: (to.0 + dx, to.1 + dy),
                width,
                color,
            },
            Item::Check(area, color) => Item::Check(area.moved(dx, dy), color),
            Item::Image(area, image) => Item::Image(area.moved(dx, dy), image),
            Item::Link(area, target) => Item::Link(area.moved(dx, dy), target),
        }
    }
}
