use std::cell::RefCell;
use std::collections::BTreeSet;
use std::ops::Range;
use std::str::FromStr;
use std::sync::Arc;

use harfrust::{Buffer, Direction, Feature, ShapeOptions, ShaperFont};
use krilla::text::{Font as PdfFont, GlyphId, KrillaGlyph};
use resvg::usvg::fontdb;
use skrifa::MetadataProvider;

const BUNDLED: [&[u8]; 11] = [
    include_bytes!("../../../../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../../../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../../../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../../../../assets/fonts/Inter-SemiBoldItalic.ttf"),
    include_bytes!("../../../../../assets/fonts/Sora-SemiBold.ttf"),
    include_bytes!("../../../../../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../../../assets/fonts/JetBrainsMono-SemiBold.ttf"),
    include_bytes!("../../../../../assets/fonts/JetBrainsMono-Italic.ttf"),
    include_bytes!("../../../../../assets/fonts/NotoSansArabic-Regular.ttf"),
    include_bytes!("../../../../../assets/fonts/NotoSansArabic-SemiBold.ttf"),
    include_bytes!("../../../../../assets/fonts/NotoEmoji-Regular.ttf"),
];

const INTER: usize = 0;
const INTER_BOLD: usize = 1;
const INTER_ITALIC: usize = 2;
const INTER_BOLD_ITALIC: usize = 3;
const SORA: usize = 4;
const MONO: usize = 5;
const MONO_BOLD: usize = 6;
const MONO_ITALIC: usize = 7;
const ARABIC: usize = 8;
const ARABIC_BOLD: usize = 9;
const EMOJI: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Family {
    Text,
    Display,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Face {
    pub(super) family: Family,
    pub(super) bold: bool,
    pub(super) italic: bool,
}

impl Face {
    pub(super) const TEXT: Face = Face {
        family: Family::Text,
        bold: false,
        italic: false,
    };
    pub(super) const MONO: Face = Face {
        family: Family::Mono,
        bold: false,
        italic: false,
    };

    pub(super) fn bold(self) -> Face {
        Face { bold: true, ..self }
    }

    pub(super) fn italic(self) -> Face {
        Face {
            italic: true,
            ..self
        }
    }

    fn primary(self) -> usize {
        match (self.family, self.bold, self.italic) {
            (Family::Text, false, false) => INTER,
            (Family::Text, true, false) => INTER_BOLD,
            (Family::Text, false, true) => INTER_ITALIC,
            (Family::Text | Family::Display, _, true) => INTER_BOLD_ITALIC,
            (Family::Display, _, false) => SORA,
            (Family::Mono, _, true) => MONO_ITALIC,
            (Family::Mono, true, false) => MONO_BOLD,
            (Family::Mono, false, false) => MONO,
        }
    }

    fn chain(self) -> [usize; 5] {
        let strong = self.bold || self.family == Family::Display;
        [
            self.primary(),
            if strong { INTER_BOLD } else { INTER },
            if strong { ARABIC_BOLD } else { ARABIC },
            EMOJI,
            MONO,
        ]
    }
}

pub(super) struct Metrics {
    pub(super) ascent: f32,
    pub(super) descent: f32,
}

struct Loaded {
    shaper: harfrust::Font,
    pdf: PdfFont,
    features: Vec<Feature>,
    metrics: Metrics,
}

pub(super) struct Fonts {
    loaded: Vec<Loaded>,
    missing: RefCell<BTreeSet<char>>,
}

fn features(index: usize) -> Vec<Feature> {
    let names: &[&str] = match index {
        INTER | INTER_BOLD | INTER_ITALIC | INTER_BOLD_ITALIC => &["cv11", "ss03"],
        MONO | MONO_BOLD | MONO_ITALIC => &["-calt", "-liga"],
        _ => &[],
    };
    names
        .iter()
        .filter_map(|name| Feature::from_str(name).ok())
        .collect()
}

fn load(
    data: impl Into<harfrust::font::Source>,
    pdf: krilla::Data,
    face: u32,
    index: usize,
) -> Option<Loaded> {
    let shaper = harfrust::Font::new(data, face)?;
    let units = shaper.units_per_em().max(1) as f32;
    let line = shaper.metrics().h_line()?;
    let metrics = Metrics {
        ascent: line.ascender.to_f32() / units,
        descent: -line.descender.to_f32() / units,
    };
    Some(Loaded {
        pdf: PdfFont::new(pdf, face)?,
        shaper,
        features: features(index),
        metrics,
    })
}

pub(super) struct SystemFont {
    data: Arc<Vec<u8>>,
    index: u32,
}

const PREFERRED: [&str; 12] = [
    "Noto Sans CJK SC",
    "Noto Sans SC",
    "Source Han Sans SC",
    "Noto Sans CJK JP",
    "Noto Sans CJK KR",
    "Noto Sans",
    "DejaVu Sans",
    "WenQuanYi Micro Hei",
    "Droid Sans Fallback",
    "Microsoft YaHei",
    "PingFang SC",
    "Arial Unicode MS",
];

const MAX_SYSTEM_FONTS: usize = 4;
const MAX_FACES_READ: usize = 400;

fn rank(face: &fontdb::FaceInfo) -> (usize, u16, bool) {
    let preferred = face
        .families
        .iter()
        .filter_map(|(name, _)| PREFERRED.iter().position(|p| p.eq_ignore_ascii_case(name)))
        .min()
        .unwrap_or(PREFERRED.len());
    (
        preferred,
        face.weight.0.abs_diff(400),
        face.style != fontdb::Style::Normal,
    )
}

fn covered(data: &[u8], index: u32, wanted: &BTreeSet<char>) -> BTreeSet<char> {
    skrifa::FontRef::from_index(data, index)
        .map(|face| {
            let charmap = face.charmap();
            wanted
                .iter()
                .copied()
                .filter(|c| charmap.map(*c).is_some_and(|glyph| glyph.to_u32() != 0))
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn system_fallbacks(text: &str) -> Vec<SystemFont> {
    let Ok(bundled) = Fonts::new(&[]) else {
        return Vec::new();
    };
    let mut wanted: BTreeSet<char> = text
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace() && !is_sticky(*c))
        .filter(|c| !(0..bundled.loaded.len()).any(|f| bundled.covers(f, *c)))
        .collect();
    if wanted.is_empty() {
        return Vec::new();
    }
    let database = mermaid_rs_renderer::font_database();
    let mut faces: Vec<&fontdb::FaceInfo> = database.faces().collect();
    faces.sort_by_key(|face| rank(face));
    let mut found = Vec::new();
    for face in faces.into_iter().take(MAX_FACES_READ) {
        if wanted.is_empty() || found.len() >= MAX_SYSTEM_FONTS {
            break;
        }
        let picked = database.with_face_data(face.id, |data, index| {
            let hits = covered(data, index, &wanted);
            (!hits.is_empty()).then(|| (hits, data.to_vec(), index))
        });
        if let Some(Some((hits, data, index))) = picked {
            wanted.retain(|c| !hits.contains(c));
            found.push(SystemFont {
                data: Arc::new(data),
                index,
            });
        }
    }
    found
}

pub(super) fn is_sticky(c: char) -> bool {
    matches!(c, '\u{200c}' | '\u{200d}' | '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
        || is_mark(c)
}

fn is_mark(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036f | 0x0610..=0x061a | 0x064b..=0x065f | 0x0670 | 0x06d6..=0x06ed | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x20d0..=0x20ff | 0xfe20..=0xfe2f)
}

pub(super) fn is_neutral(c: char) -> bool {
    !c.is_alphanumeric() && !is_mark(c)
}

impl Fonts {
    pub(super) fn new(system: &[SystemFont]) -> anyhow::Result<Fonts> {
        let mut loaded = BUNDLED
            .iter()
            .enumerate()
            .map(|(index, data)| {
                load(*data, krilla::Data::from(*data), 0, index)
                    .ok_or_else(|| anyhow::anyhow!("the bundled font {index} could not be read"))
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        loaded.extend(system.iter().filter_map(|font| {
            let shared: Arc<dyn AsRef<[u8]> + Send + Sync> = font.data.clone();
            load(
                shared,
                krilla::Data::from(font.data.clone()),
                font.index,
                usize::MAX,
            )
        }));
        Ok(Fonts {
            loaded,
            missing: RefCell::new(BTreeSet::new()),
        })
    }

    pub(super) fn pdf(&self, font: usize) -> &PdfFont {
        &self.loaded[font].pdf
    }

    pub(super) fn metrics(&self, face: Face) -> &Metrics {
        &self.loaded[face.primary()].metrics
    }

    #[cfg(test)]
    pub(super) fn missing(&self) -> BTreeSet<char> {
        self.missing.borrow().clone()
    }

    fn covers(&self, font: usize, c: char) -> bool {
        self.loaded[font].shaper.charmap().map_unicode(c).is_some()
    }

    pub(super) fn keeps(&self, font: usize, c: char) -> bool {
        is_sticky(c) || (is_neutral(c) && self.covers(font, c))
    }

    pub(super) fn font_for(&self, face: Face, c: char) -> usize {
        if c.is_control() {
            return face.primary();
        }
        if let Some(found) = face
            .chain()
            .into_iter()
            .chain(BUNDLED.len()..self.loaded.len())
            .find(|f| self.covers(*f, c))
        {
            return found;
        }
        self.missing.borrow_mut().insert(c);
        face.primary()
    }

    pub(super) fn shape(
        &self,
        font: usize,
        text: &str,
        range: Range<usize>,
        rtl: bool,
    ) -> Vec<KrillaGlyph> {
        let loaded = &self.loaded[font];
        let mut shaped = Buffer::new();
        shaped.push_str(&text[range.clone()]);
        shaped.set_direction(if rtl {
            Direction::RightToLeft
        } else {
            Direction::LeftToRight
        });
        shaped.guess_segment_properties();
        let shaper = ShaperFont::new(&loaded.shaper);
        if harfrust::shape(
            &shaper,
            &mut shaped,
            ShapeOptions::new().features(&loaded.features),
        )
        .is_err()
        {
            return Vec::new();
        }
        let units = loaded.shaper.units_per_em().max(1) as f32;
        let mut starts: Vec<usize> = shaped
            .glyph_infos()
            .iter()
            .map(|info| range.start + info.cluster as usize)
            .collect();
        starts.sort_unstable();
        starts.dedup();
        let end_of = |start: usize| {
            starts
                .get(starts.partition_point(|s| *s <= start))
                .copied()
                .unwrap_or(range.end)
        };
        shaped
            .glyph_infos()
            .iter()
            .zip(shaped.glyph_positions())
            .map(|(info, position)| {
                let start = range.start + info.cluster as usize;
                KrillaGlyph::new(
                    GlyphId::new(info.glyph_id),
                    position.x_advance as f32 / units,
                    position.x_offset as f32 / units,
                    position.y_offset as f32 / units,
                    position.y_advance as f32 / units,
                    start..end_of(start),
                    None,
                )
            })
            .collect()
    }
}
