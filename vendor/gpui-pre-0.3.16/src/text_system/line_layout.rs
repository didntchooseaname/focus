use crate::{FontId, GlyphId, Pixels, PlatformTextSystem, Point, SharedString, Size, point, px};
use gpui_util::collections::{FxHashMap, FxHashSet};
use itertools::Itertools;
use smallvec::SmallVec;
use std::{
    borrow::Borrow,
    cell::RefCell,
    cmp,
    hash::{Hash, Hasher},
    ops::Range,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use super::LineWrapper;

/// A laid out and styled line of text
#[derive(Default, Debug)]
pub struct LineLayout {
    /// The font size for this line
    pub font_size: Pixels,
    /// The width of the line
    pub width: Pixels,
    /// The ascent of the line
    pub ascent: Pixels,
    /// The descent of the line
    pub descent: Pixels,
    /// The shaped runs that make up this line
    pub runs: Vec<ShapedRun>,
    /// The length of the line in utf-8 bytes
    pub len: usize,
}

/// A run of text that has been shaped .
#[derive(Debug, Clone)]
pub struct ShapedRun {
    /// The font id for this run
    pub font_id: FontId,
    /// The glyphs that make up this run
    pub glyphs: ShapedGlyphs,
}

/// Glyphs in paint order, with the order of their source byte indices recorded.
#[derive(Clone, Debug, Default)]
pub struct ShapedGlyphs {
    glyphs: Vec<ShapedGlyph>,
    order: GlyphIndexOrder,
}

/// Order of source byte indices when visiting glyphs in paint order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum GlyphIndexOrder {
    /// The sequence is empty or all indices are equal.
    #[default]
    Constant,
    /// Indices never decrease, and at least one pair increases.
    Ascending,
    /// Indices never increase, and at least one pair decreases.
    Descending,
    /// Indices both increase and decrease.
    Unordered,
}

impl GlyphIndexOrder {
    fn between(first: usize, second: usize) -> Self {
        match first.cmp(&second) {
            cmp::Ordering::Less => Self::Ascending,
            cmp::Ordering::Equal => Self::Constant,
            cmp::Ordering::Greater => Self::Descending,
        }
    }

    fn combine(self, other: Self) -> Self {
        use GlyphIndexOrder::{Ascending, Constant, Descending, Unordered};
        match (self, other) {
            (Constant, order) | (order, Constant) => order,
            (Ascending, Ascending) => Ascending,
            (Descending, Descending) => Descending,
            (Ascending, Descending | Unordered)
            | (Descending, Ascending | Unordered)
            | (Unordered, Ascending | Descending | Unordered) => Unordered,
        }
    }
}

impl ShapedGlyphs {
    /// Reuse a glyph buffer, scanning its indices in paint order to classify their order.
    pub fn from_vec(glyphs: Vec<ShapedGlyph>) -> Self {
        let mut order = GlyphIndexOrder::Constant;
        for pair in glyphs.windows(2) {
            order = order.combine(GlyphIndexOrder::between(pair[0].index, pair[1].index));
            if order == GlyphIndexOrder::Unordered {
                break;
            }
        }
        Self { glyphs, order }
    }

    /// Create an empty sequence with room for at least `capacity` glyphs.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            glyphs: Vec::with_capacity(capacity),
            order: GlyphIndexOrder::Constant,
        }
    }

    /// Recover the glyph buffer for edits that may change its order.
    pub fn into_vec(self) -> Vec<ShapedGlyph> {
        self.glyphs
    }

    pub(crate) fn positions_mut(&mut self) -> impl Iterator<Item = &mut Point<Pixels>> {
        self.glyphs.iter_mut().map(|glyph| &mut glyph.position)
    }

    /// Append a glyph in paint order.
    pub fn push(&mut self, glyph: ShapedGlyph) {
        if let Some(last) = self.last() {
            self.order = self
                .order
                .combine(GlyphIndexOrder::between(last.index, glyph.index));
        }
        self.glyphs.push(glyph);
    }

    /// Move another sequence of glyphs onto the end of this one.
    pub fn append(&mut self, other: &mut Self) {
        if let (Some(last), Some(first)) = (self.last(), other.first()) {
            self.order = self
                .order
                .combine(GlyphIndexOrder::between(last.index, first.index));
        }
        self.order = self.order.combine(std::mem::take(&mut other.order));
        self.glyphs.append(&mut other.glyphs);
    }

    /// Move a segment's glyphs into the coordinate space of its containing line.
    pub fn translate(&mut self, text_offset: usize, x_offset: Pixels) {
        for glyph in &mut self.glyphs {
            glyph.index += text_offset;
            glyph.position.x += x_offset;
        }
    }

    fn split_at_index(&self, byte_index: usize, x_offset: Pixels) -> (Self, Self) {
        let rebase = |glyph: &ShapedGlyph| ShapedGlyph {
            index: glyph.index - byte_index,
            position: point(glyph.position.x - x_offset, glyph.position.y),
            ..*glyph
        };
        let (left, right) = match self.order {
            GlyphIndexOrder::Constant | GlyphIndexOrder::Ascending => {
                self.split_at(self.partition_point(|glyph| glyph.index < byte_index))
            }
            GlyphIndexOrder::Descending => {
                let (right, left) =
                    self.split_at(self.partition_point(|glyph| glyph.index >= byte_index));
                (left, right)
            }
            GlyphIndexOrder::Unordered => {
                let mut left = Self::default();
                let mut right = Self::default();
                for glyph in self.iter() {
                    if glyph.index < byte_index {
                        left.push(glyph.clone());
                    } else {
                        right.push(rebase(glyph));
                    }
                }
                return (left, right);
            }
        };
        let order = |slice: &[ShapedGlyph]| {
            if slice.first().map(|g| g.index) == slice.last().map(|g| g.index) {
                GlyphIndexOrder::Constant
            } else {
                self.order
            }
        };
        (
            Self {
                glyphs: left.to_vec(),
                order: order(left),
            },
            Self {
                glyphs: right.iter().map(rebase).collect(),
                order: order(right),
            },
        )
    }
}

impl std::ops::Deref for ShapedGlyphs {
    type Target = [ShapedGlyph];

    fn deref(&self) -> &Self::Target {
        &self.glyphs
    }
}

impl FromIterator<ShapedGlyph> for ShapedGlyphs {
    fn from_iter<T: IntoIterator<Item = ShapedGlyph>>(iter: T) -> Self {
        let iter = iter.into_iter();
        let mut result = Self::with_capacity(iter.size_hint().0);
        for glyph in iter {
            result.push(glyph);
        }
        result
    }
}

impl<'a> IntoIterator for &'a ShapedGlyphs {
    type Item = &'a ShapedGlyph;
    type IntoIter = std::slice::Iter<'a, ShapedGlyph>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl IntoIterator for ShapedGlyphs {
    type Item = ShapedGlyph;
    type IntoIter = std::vec::IntoIter<ShapedGlyph>;

    fn into_iter(self) -> Self::IntoIter {
        self.glyphs.into_iter()
    }
}

/// A single glyph, ready to paint.
#[derive(Clone, Debug)]
pub struct ShapedGlyph {
    /// The ID for this glyph, as determined by the text system.
    pub id: GlyphId,

    /// The position of this glyph in its containing line.
    pub position: Point<Pixels>,

    /// The index of this glyph in the original text.
    pub index: usize,

    /// Whether this glyph is an emoji
    pub is_emoji: bool,
}

impl LineLayout {
    /// The index for the character at the given x coordinate
    pub fn index_for_x(&self, x: Pixels) -> Option<usize> {
        if x >= self.width {
            None
        } else {
            for run in self.runs.iter().rev() {
                for glyph in run.glyphs.iter().rev() {
                    if glyph.position.x <= x {
                        return Some(glyph.index);
                    }
                }
            }
            Some(0)
        }
    }

    /// closest_index_for_x returns the character boundary closest to the given x coordinate
    /// (e.g. to handle aligning up/down arrow keys)
    pub fn closest_index_for_x(&self, x: Pixels) -> usize {
        // Focus: right-to-left runs (line_caret.rs).
        self.caret_line().caret_index(x)
    }

    /// The x position of the character at the given index
    pub fn x_for_index(&self, index: usize) -> Pixels {
        // Focus: right-to-left runs (line_caret.rs).
        self.caret_line().caret_x(index)
    }

    /// The corresponding Font at the given index
    pub fn font_id_for_index(&self, index: usize) -> Option<FontId> {
        for run in &self.runs {
            for glyph in &run.glyphs {
                if glyph.index >= index {
                    return Some(run.font_id);
                }
            }
        }
        None
    }

    /// Split this layout at a byte index, returning `(prefix, suffix)`.
    ///
    /// - `prefix` contains glyphs for bytes `[0, byte_index)` with original positions.
    ///   Its width equals the x-advance up to the split point.
    /// - `suffix` contains glyphs for bytes `[byte_index, len)` with positions
    ///   shifted left so the first glyph starts at x=0, and byte indices rebased to 0.
    /// - `font_size`, `ascent`, and `descent` are copied to both halves.
    pub fn split_at(&self, byte_index: usize) -> (LineLayout, LineLayout) {
        let x_offset = self.x_for_index(byte_index);

        // Partition glyph runs. A single run may contribute glyphs to both halves.
        let mut left_runs = Vec::new();
        let mut right_runs = Vec::new();

        for run in &self.runs {
            let (left_glyphs, right_glyphs) = run.glyphs.split_at_index(byte_index, x_offset);

            if !left_glyphs.is_empty() {
                left_runs.push(ShapedRun {
                    font_id: run.font_id,
                    glyphs: left_glyphs,
                });
            }

            if !right_glyphs.is_empty() {
                right_runs.push(ShapedRun {
                    font_id: run.font_id,
                    glyphs: right_glyphs,
                });
            }
        }

        let left = LineLayout {
            font_size: self.font_size,
            width: x_offset,
            ascent: self.ascent,
            descent: self.descent,
            runs: left_runs,
            len: byte_index,
        };

        let right = LineLayout {
            font_size: self.font_size,
            width: self.width - x_offset,
            ascent: self.ascent,
            descent: self.descent,
            runs: right_runs,
            len: self.len - byte_index,
        };

        (left, right)
    }

    /// Focus patch: puts the glyphs in screen order, left to right, as `line_caret.rs`,
    /// `index_for_x` and `paint_line` read them. cosmic-text 0.19 gives the glyphs of a
    /// right-to-left run in logical order, right to left on screen. A line already in
    /// screen order is left as it is.
    pub fn put_glyphs_in_screen_order(&mut self) {
        let in_order = self
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .map(|glyph| glyph.position.x)
            .is_sorted();
        if in_order {
            return;
        }
        let mut placed: Vec<(FontId, ShapedGlyph)> = std::mem::take(&mut self.runs)
            .into_iter()
            .flat_map(|run| {
                let font_id = run.font_id;
                run.glyphs.into_iter().map(move |glyph| (font_id, glyph))
            })
            .collect();
        placed.sort_by(|a, b| f32::from(a.1.position.x).total_cmp(&f32::from(b.1.position.x)));
        for (font_id, glyph) in placed {
            match self.runs.last_mut() {
                Some(run) if run.font_id == font_id => run.glyphs.push(glyph),
                _ => self.runs.push(ShapedRun {
                    font_id,
                    glyphs: ShapedGlyphs::from_vec(vec![glyph]),
                }),
            }
        }
    }

    /// Focus patch: adds `spacing` between each two neighbouring characters of the line on
    /// screen, after shaping (CSS `letter-spacing`), and changes its width by the sum. Nothing
    /// is added beside a right-to-left character (no tracking on Arabic), between the glyphs
    /// of one character, nor after the last character of the line. Painting, wrapping,
    /// carets and hit tests all read the moved positions.
    pub fn apply_letter_spacing(&mut self, text: &str, spacing: Pixels) {
        if spacing == Pixels::ZERO {
            return;
        }
        let mut order: Vec<(usize, usize)> = self
            .runs
            .iter()
            .enumerate()
            .flat_map(|(run_ix, run)| (0..run.glyphs.len()).map(move |glyph_ix| (run_ix, glyph_ix)))
            .collect();
        order.sort_by(|a, b| {
            let x = |(run_ix, glyph_ix): (usize, usize)| {
                f32::from(self.runs[run_ix].glyphs[glyph_ix].position.x)
            };
            x(*a).total_cmp(&x(*b))
        });
        let mut shift = Pixels::ZERO;
        let mut previous: Option<(usize, bool)> = None;
        for (run_ix, glyph_ix) in order {
            let glyph = &mut self.runs[run_ix].glyphs.glyphs[glyph_ix];
            let spaced = text
                .get(glyph.index..)
                .and_then(|rest| rest.chars().next())
                .is_some_and(|c| !is_right_to_left(c));
            if let Some((index, previous_spaced)) = previous
                && index != glyph.index
                && previous_spaced
                && spaced
            {
                shift += spacing;
            }
            glyph.position.x += shift;
            previous = Some((glyph.index, spaced));
        }
        self.width += shift;
    }

    /// The wrap boundaries of this line for `wrap_width`, at most `max_lines` lines (Focus
    /// patch: public, for the tests of `apply_letter_spacing`).
    pub fn compute_wrap_boundaries(
        &self,
        text: &str,
        wrap_width: Pixels,
        max_lines: Option<usize>,
    ) -> SmallVec<[WrapBoundary; 1]> {
        self.compute_wrap_boundaries_in(text, wrap_width, max_lines, &mut WrapScratch::default())
    }

    fn compute_wrap_boundaries_in(
        &self,
        text: &str,
        wrap_width: Pixels,
        max_lines: Option<usize>,
        scratch: &mut WrapScratch,
    ) -> SmallVec<[WrapBoundary; 1]> {
        let mut boundaries = SmallVec::new();
        let mut current_segment: Option<Range<usize>> = None;
        let mut last_candidate_ix = None;
        let mut last_candidate_x = px(0.);
        let mut last_boundary = WrapBoundary {
            run_ix: 0,
            glyph_ix: 0,
        };
        let mut last_boundary_x = px(0.);
        // Shaping can combine characters across a line break opportunity, so we ignore those
        // break opportunities that would separate them.
        let WrapScratch {
            glyph_indices,
            break_indices,
        } = scratch;
        glyph_indices.clear();
        glyph_indices.extend(
            self.runs
                .iter()
                .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.index)),
        );
        break_indices.clear();
        break_indices
            .extend(LineWrapper::break_indices(text).filter(|index| glyph_indices.contains(index)));
        let mut glyphs = self
            .runs
            .iter()
            .enumerate()
            .flat_map(move |(run_ix, run)| {
                run.glyphs.iter().enumerate().map(move |(glyph_ix, glyph)| {
                    (
                        WrapBoundary { run_ix, glyph_ix },
                        glyph.index,
                        glyph.position.x,
                    )
                })
            })
            .dedup_by(|(_, previous_index, ..), (_, index, ..)| previous_index == index)
            .peekable();

        while let Some((boundary, index, x)) = glyphs.next() {
            let byte = text.as_bytes()[index];
            if byte == b'\n' {
                continue;
            }

            if byte != b' '
                && current_segment
                    .as_ref()
                    .is_none_or(|segment| !segment.contains(&index))
            {
                // Detect transitions between line-break segments rather than matching glyph
                // indices directly, to accommodate RTL text. Workaround for the lack of complete
                // UAX #9 support.
                let segment = break_indices.partition_point(|break_index| *break_index <= index);
                if current_segment.is_some() {
                    last_candidate_ix = Some(boundary);
                    last_candidate_x = x;
                }
                let start = segment
                    .checked_sub(1)
                    .and_then(|previous| break_indices.get(previous))
                    .copied()
                    .unwrap_or(0);
                let end = break_indices.get(segment).copied().unwrap_or(text.len());
                current_segment = Some(start..end);
            }

            let next_x = glyphs.peek().map_or(self.width, |(_, _, x)| *x);
            let width = next_x - last_boundary_x;

            if width > wrap_width && boundary > last_boundary {
                // When used line_clamp, we should limit the number of lines.
                if let Some(max_lines) = max_lines
                    && boundaries.len() >= max_lines.saturating_sub(1)
                {
                    break;
                }

                if let Some(last_candidate_ix) = last_candidate_ix.take() {
                    last_boundary = last_candidate_ix;
                    last_boundary_x = last_candidate_x;
                } else {
                    last_boundary = boundary;
                    last_boundary_x = x;
                }
                boundaries.push(last_boundary);
            }
        }

        boundaries
    }
}

/// A line of text that has been wrapped to fit a given width
#[derive(Default, Debug)]
pub struct WrappedLineLayout {
    /// The line layout, pre-wrapping.
    pub unwrapped_layout: Arc<LineLayout>,

    /// The boundaries at which the line was wrapped
    pub wrap_boundaries: SmallVec<[WrapBoundary; 1]>,

    /// The width of the line, if it was wrapped
    pub wrap_width: Option<Pixels>,
}

/// A boundary at which a line was wrapped
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct WrapBoundary {
    /// The index in the run just before the line was wrapped
    pub run_ix: usize,
    /// The index of the glyph just before the line was wrapped
    pub glyph_ix: usize,
}

impl WrappedLineLayout {
    /// The length of the underlying text, in utf8 bytes.
    pub fn len(&self) -> usize {
        self.unwrapped_layout.len
    }

    /// The width of this line, in pixels, whether or not it was wrapped.
    pub fn width(&self) -> Pixels {
        self.wrap_width
            .unwrap_or(Pixels::MAX)
            .min(self.unwrapped_layout.width)
    }

    /// The size of the whole wrapped text, for the given line_height.
    /// can span multiple lines if there are multiple wrap boundaries.
    pub fn size(&self, line_height: Pixels) -> Size<Pixels> {
        Size {
            width: self.width(),
            height: line_height * (self.wrap_boundaries.len() + 1),
        }
    }

    /// The ascent of a line in this layout
    pub fn ascent(&self) -> Pixels {
        self.unwrapped_layout.ascent
    }

    /// The descent of a line in this layout
    pub fn descent(&self) -> Pixels {
        self.unwrapped_layout.descent
    }

    /// The wrap boundaries in this layout
    pub fn wrap_boundaries(&self) -> &[WrapBoundary] {
        &self.wrap_boundaries
    }

    /// The font size of this layout
    pub fn font_size(&self) -> Pixels {
        self.unwrapped_layout.font_size
    }

    /// The runs in this layout, sans wrapping
    pub fn runs(&self) -> &[ShapedRun] {
        &self.unwrapped_layout.runs
    }

    /// The index corresponding to a given position in this layout for the given line height.
    ///
    /// See also [`Self::closest_index_for_position`].
    pub fn index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self._index_for_position(position, line_height, false)
    }

    /// The closest index to a given position in this layout for the given line height.
    ///
    /// Closest means the character boundary closest to the given position.
    ///
    /// See also [`LineLayout::closest_index_for_x`].
    pub fn closest_index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
    ) -> Result<usize, usize> {
        self._index_for_position(position, line_height, true)
    }

    fn _index_for_position(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
        closest: bool,
    ) -> Result<usize, usize> {
        // Focus: visual lines by their glyphs, right-to-left ones included (line_caret.rs).
        let lines = self.caret_lines();
        let Some(line) = lines.get((position.y / line_height).max(0.) as usize) else {
            return Err(0);
        };
        let x = position.x + line.start_x;
        let inside = x >= line.start_x && x < line.end_x;
        let index = match self.unwrapped_layout.index_for_x(x) {
            Some(index) if inside && !closest => index,
            // The shaper can place a trailing zero-width wrap boundary glyph slightly past
            // the line's width, so the row can extend past where `index_for_x` has glyphs.
            None if inside && !closest => return Err(line.bytes.end),
            _ => line.caret_index(x),
        };
        if inside { Ok(index) } else { Err(index) }
    }

    /// Returns the pixel position for the given byte index.
    pub fn position_for_index(&self, index: usize, line_height: Pixels) -> Option<Point<Pixels>> {
        // Focus: right-to-left runs and lines (line_caret.rs).
        (index <= self.len()).then(|| self.caret_position(index, line_height))
    }
}

/// Moves the layouts in `unused` that are held outside the cache into `cache`, and drops
/// the rest. The two never share a key, so only the smaller map's entries are moved.
fn keep_held_layouts<V>(
    cache: &mut FxHashMap<Arc<CacheKey>, Arc<V>>,
    unused: &mut FxHashMap<Arc<CacheKey>, Arc<V>>,
) {
    unused.retain(|_, layout| Arc::strong_count(layout) > 1);
    if unused.len() > cache.len() {
        std::mem::swap(cache, unused);
    }
    cache.extend(unused.drain());
}

pub(crate) struct LineLayoutCache {
    state: RefCell<LineLayoutCacheState>,
    wrap_scratch: RefCell<WrapScratch>,
    platform_text_system: Arc<dyn PlatformTextSystem>,
    /// Advances when [`TextSystem::add_fonts`] successfully changes the font database.
    font_generation: Arc<AtomicUsize>,
    /// Records the generation represented by both frame caches.
    cached_font_generation: AtomicUsize,
}

#[derive(Default)]
struct WrapScratch {
    glyph_indices: FxHashSet<usize>,
    break_indices: Vec<usize>,
}

#[derive(Default)]
struct LineLayoutCacheState {
    previous_frame: FrameCache,
    current_frame: FrameCache,
}

#[derive(Default)]
struct FrameCache {
    lines: FxHashMap<Arc<CacheKey>, Arc<LineLayout>>,
    wrapped_lines: FxHashMap<Arc<CacheKey>, Arc<WrappedLineLayout>>,
    used_lines: Vec<Arc<CacheKey>>,
    used_wrapped_lines: Vec<Arc<CacheKey>>,
}

#[derive(Clone, Default)]
pub(crate) struct LineLayoutIndex {
    font_generation: usize,
    lines_index: usize,
    wrapped_lines_index: usize,
}

impl LineLayoutCache {
    pub fn new(
        platform_text_system: Arc<dyn PlatformTextSystem>,
        font_generation: Arc<AtomicUsize>,
    ) -> Self {
        let cached_font_generation = font_generation.load(Ordering::Acquire);
        Self {
            state: RefCell::default(),
            wrap_scratch: RefCell::default(),
            platform_text_system,
            font_generation,
            cached_font_generation: AtomicUsize::new(cached_font_generation),
        }
    }

    pub fn layout_index(&self) -> LineLayoutIndex {
        let font_generation = self.clear_if_font_generation_changed();
        let state = self.state.borrow();
        let frame = &state.current_frame;
        LineLayoutIndex {
            font_generation,
            lines_index: frame.used_lines.len(),
            wrapped_lines_index: frame.used_wrapped_lines.len(),
        }
    }

    pub fn reuse_layouts(&self, range: Range<LineLayoutIndex>) {
        let font_generation = self.clear_if_font_generation_changed();
        if range.start.font_generation != font_generation
            || range.end.font_generation != font_generation
        {
            return;
        }
        let mut state = self.state.borrow_mut();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *state;

        for key in &previous_frame.used_lines[range.start.lines_index..range.end.lines_index] {
            if let Some((key, line)) = previous_frame.lines.remove_entry(key) {
                current_frame.lines.insert(key, line);
            }
            current_frame.used_lines.push(key.clone());
        }

        for key in &previous_frame.used_wrapped_lines
            [range.start.wrapped_lines_index..range.end.wrapped_lines_index]
        {
            if let Some((key, line)) = previous_frame.wrapped_lines.remove_entry(key) {
                current_frame.wrapped_lines.insert(key, line);
            }
            current_frame.used_wrapped_lines.push(key.clone());
        }
    }

    pub fn truncate_layouts(&self, index: LineLayoutIndex) {
        let font_generation = self.clear_if_font_generation_changed();
        if index.font_generation != font_generation {
            return;
        }
        let mut state = self.state.borrow_mut();
        let current_frame = &mut state.current_frame;
        current_frame.used_lines.truncate(index.lines_index);
        current_frame
            .used_wrapped_lines
            .truncate(index.wrapped_lines_index);
    }

    pub fn finish_frame(&self) {
        let _font_generation = self.clear_if_font_generation_changed();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *self.state.borrow_mut();
        std::mem::swap(previous_frame, current_frame);
        // Text that kept its measurement isn't shaped again, so the layouts it holds must
        // stay cached. Wrapped lines go first, since they hold their unwrapped lines.
        keep_held_layouts(
            &mut previous_frame.wrapped_lines,
            &mut current_frame.wrapped_lines,
        );
        keep_held_layouts(&mut previous_frame.lines, &mut current_frame.lines);
        current_frame.used_lines.clear();
        current_frame.used_wrapped_lines.clear();
    }

    #[cfg(test)]
    pub(crate) fn last_frame_wrapped_line_count(&self) -> usize {
        self.state.borrow().previous_frame.used_wrapped_lines.len()
    }

    pub fn layout_wrapped_line<Text>(
        &self,
        text: Text,
        font_size: Pixels,
        letter_spacing: Pixels,
        runs: &[FontRun],
        wrap_width: Option<Pixels>,
        max_lines: Option<usize>,
    ) -> Arc<WrappedLineLayout>
    where
        Text: AsRef<str>,
        SharedString: From<Text>,
    {
        let _font_generation = self.clear_if_font_generation_changed();
        let key = &CacheKeyRef {
            text: text.as_ref(),
            font_size,
            letter_spacing,
            runs,
            wrap_width,
            max_lines,
            force_width: None,
        } as &dyn AsCacheKeyRef;

        let state = self.state.borrow();
        if let Some(layout) = state.current_frame.wrapped_lines.get(key) {
            return layout.clone();
        }
        drop(state);

        let mut state = self.state.borrow_mut();
        let previous_frame_entry = state.previous_frame.wrapped_lines.remove_entry(key);
        if let Some((key, layout)) = previous_frame_entry {
            state
                .current_frame
                .wrapped_lines
                .insert(key.clone(), layout.clone());
            state.current_frame.used_wrapped_lines.push(key);
            layout
        } else {
            drop(state);
            let text = SharedString::from(text);
            let mut unwrapped_layout =
                self.layout_line::<&SharedString>(&text, font_size, letter_spacing, runs, None);
            let wrap_boundaries = match wrap_width {
                // Focus patch: right-to-left text is cut in logical order and laid out in
                // screen order, see `wrap_logically`.
                _ if has_right_to_left(&text) => {
                    let (layout, boundaries) = self.wrap_logically(
                        &text,
                        font_size,
                        letter_spacing,
                        runs,
                        &unwrapped_layout,
                        wrap_width.unwrap_or(Pixels::MAX),
                        max_lines,
                    );
                    unwrapped_layout = layout;
                    boundaries
                }
                Some(wrap_width) => unwrapped_layout.compute_wrap_boundaries_in(
                    text.as_ref(),
                    wrap_width,
                    max_lines,
                    &mut self.wrap_scratch.borrow_mut(),
                ),
                None => SmallVec::new(),
            };
            let layout = Arc::new(WrappedLineLayout {
                unwrapped_layout,
                wrap_boundaries,
                wrap_width,
            });
            let key = Arc::new(CacheKey {
                text,
                font_size,
                letter_spacing,
                runs: SmallVec::from(runs),
                wrap_width,
                max_lines,
                force_width: None,
            });

            let mut state = self.state.borrow_mut();
            state
                .current_frame
                .wrapped_lines
                .insert(key.clone(), layout.clone());
            state.current_frame.used_wrapped_lines.push(key);

            layout
        }
    }

    /// Focus patch. The glyphs of a right-to-left run come in screen order with decreasing
    /// byte indices, so `compute_wrap_boundaries`, which walks glyphs in screen order, puts
    /// the logically last words of an Arabic paragraph on its first line. Here the text is
    /// cut in logical order (advances measured on screen, breaks from `LineWrapper`, at
    /// shaped cluster starts), each line is shaped on its own, its glyphs are put in screen
    /// order, left to right, and the lines are laid end to end, so each wrap boundary is
    /// the leftmost glyph of its line.
    fn wrap_logically(
        &self,
        text: &SharedString,
        font_size: Pixels,
        letter_spacing: Pixels,
        runs: &[FontRun],
        shaped: &LineLayout,
        wrap_width: Pixels,
        max_lines: Option<usize>,
    ) -> (Arc<LineLayout>, SmallVec<[WrapBoundary; 1]>) {
        let text: &str = text.as_ref();
        let mut glyphs: Vec<&ShapedGlyph> = shaped
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .collect();
        glyphs.sort_by(|a, b| f32::from(a.position.x).total_cmp(&f32::from(b.position.x)));
        // A cluster starts at each byte index a glyph carries; its advance is the distance
        // from each of its glyphs to the right neighbour on screen.
        let mut advance: Vec<Option<Pixels>> = vec![None; text.len() + 1];
        for (ix, glyph) in glyphs.iter().enumerate() {
            let next_x = glyphs
                .get(ix + 1)
                .map_or(shaped.width, |next| next.position.x);
            if let Some(slot) = advance.get_mut(glyph.index) {
                *slot = Some(slot.unwrap_or_default() + next_x - glyph.position.x);
            }
        }
        let clusters: Vec<(usize, Pixels)> = advance
            .iter()
            .enumerate()
            .filter_map(|(ix, advance)| advance.map(|advance| (ix, advance)))
            .collect();

        let mut break_indices = LineWrapper::break_indices(text).peekable();
        let mut starts = vec![0];
        let mut line_start = 0;
        let mut width = px(0.);
        let mut seen_non_space = false;
        let mut candidate: Option<(usize, Pixels)> = None;
        for &(ix, cluster_advance) in &clusters {
            let mut breakable = false;
            while let Some(break_ix) = break_indices.next_if(|break_ix| *break_ix <= ix) {
                breakable |= break_ix > 0;
            }
            if breakable && seen_non_space && ix > line_start {
                candidate = Some((ix, width));
            }
            seen_non_space |= !text[ix..].starts_with(' ');
            width += cluster_advance;
            if width > wrap_width && ix > line_start {
                if max_lines.is_some_and(|max| starts.len() >= max) {
                    break;
                }
                let (at, before) = candidate
                    .take()
                    .filter(|(at, _)| *at > line_start)
                    .unwrap_or((ix, width - cluster_advance));
                starts.push(at);
                line_start = at;
                width -= before;
            }
        }

        let mut out = LineLayout {
            font_size,
            width: px(0.),
            ascent: shaped.ascent,
            descent: shaped.descent,
            runs: Vec::new(),
            len: text.len(),
        };
        let mut boundaries = SmallVec::new();
        for (line, &start) in starts.iter().enumerate() {
            let end = starts.get(line + 1).copied().unwrap_or(text.len());
            let mut line_runs = Vec::new();
            let mut offset = 0;
            for run in runs {
                let (run_start, run_end) = (offset, offset + run.len);
                offset = run_end;
                let len = run_end.min(end).saturating_sub(run_start.max(start));
                if len > 0 {
                    line_runs.push(FontRun {
                        len,
                        font_id: run.font_id,
                    });
                }
            }
            let piece = self.layout_line(
                &text[start..end],
                font_size,
                letter_spacing,
                &line_runs,
                None,
            );
            let mut placed: Vec<(FontId, ShapedGlyph)> = piece
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter().map(move |glyph| (run.font_id, glyph)))
                .map(|(font_id, glyph)| {
                    let glyph = ShapedGlyph {
                        position: point(glyph.position.x + out.width, glyph.position.y),
                        index: glyph.index + start,
                        ..glyph.clone()
                    };
                    (font_id, glyph)
                })
                .collect();
            placed.sort_by(|a, b| f32::from(a.1.position.x).total_cmp(&f32::from(b.1.position.x)));
            let line_first_run = out.runs.len();
            if line > 0 && !placed.is_empty() {
                boundaries.push(WrapBoundary {
                    run_ix: line_first_run,
                    glyph_ix: 0,
                });
            }
            for (font_id, glyph) in placed {
                let in_line = out.runs.len() > line_first_run;
                match out.runs.last_mut() {
                    Some(run) if in_line && run.font_id == font_id => run.glyphs.push(glyph),
                    _ => out.runs.push(ShapedRun {
                        font_id,
                        glyphs: ShapedGlyphs::from_vec(vec![glyph]),
                    }),
                }
            }
            out.width += piece.width;
            out.ascent = out.ascent.max(piece.ascent);
            out.descent = out.descent.max(piece.descent);
        }
        (Arc::new(out), boundaries)
    }

    pub fn layout_line<Text>(
        &self,
        text: Text,
        font_size: Pixels,
        letter_spacing: Pixels,
        runs: &[FontRun],
        force_width: Option<Pixels>,
    ) -> Arc<LineLayout>
    where
        Text: AsRef<str>,
        SharedString: From<Text>,
    {
        let _font_generation = self.clear_if_font_generation_changed();
        let key = &CacheKeyRef {
            text: text.as_ref(),
            font_size,
            letter_spacing,
            runs,
            wrap_width: None,
            max_lines: None,
            force_width,
        } as &dyn AsCacheKeyRef;

        let state = self.state.borrow();
        if let Some(layout) = state.current_frame.lines.get(key) {
            return layout.clone();
        }
        drop(state);

        let mut state = self.state.borrow_mut();
        let LineLayoutCacheState {
            previous_frame,
            current_frame,
        } = &mut *state;
        if let Some((key, layout)) = previous_frame.lines.remove_entry(key) {
            current_frame.lines.insert(key.clone(), layout.clone());
            current_frame.used_lines.push(key);
            layout
        } else {
            let text = SharedString::from(text);
            let mut layout = self
                .platform_text_system
                .layout_line(&text, font_size, runs);
            layout.put_glyphs_in_screen_order();
            layout.apply_letter_spacing(&text, letter_spacing);

            if let Some(force_width) = force_width {
                apply_force_width_to_layout(&mut layout, force_width);
            }

            let key = Arc::new(CacheKey {
                text,
                font_size,
                letter_spacing,
                runs: SmallVec::from(runs),
                wrap_width: None,
                max_lines: None,
                force_width,
            });
            let layout = Arc::new(layout);
            current_frame.lines.insert(key.clone(), layout.clone());
            current_frame.used_lines.push(key);
            layout
        }
    }

    fn clear_if_font_generation_changed(&self) -> usize {
        let font_generation = self.font_generation.load(Ordering::Acquire);
        if self.cached_font_generation.load(Ordering::Acquire) == font_generation {
            return font_generation;
        }

        let mut state = self.state.borrow_mut();
        if self.cached_font_generation.load(Ordering::Acquire) == font_generation {
            return font_generation;
        }

        *state = LineLayoutCacheState::default();
        self.cached_font_generation
            .store(font_generation, Ordering::Release);
        font_generation
    }
}

// Combining marks (e.g. Thai vowel signs, Arabic diacritics) are shaped by
// HarfBuzz at the same x position as their base character. The force-width
// loop must not advance the cell counter for these zero-advance glyphs,
// otherwise they get displaced into the next cell. We detect them by checking
// whether shaped x has advanced by at least half a cell beyond the last base.
fn apply_force_width_to_layout(layout: &mut LineLayout, force_width: Pixels) {
    let mut glyph_pos: usize = 0;
    // NEG_INFINITY ensures the first glyph is always classified as a base.
    let mut last_base_shaped_x = px(f32::NEG_INFINITY);
    let mut last_base_actual_x = px(0.);

    for run in layout.runs.iter_mut() {
        for position in run.glyphs.positions_mut() {
            let shaped_x = position.x;

            if shaped_x > last_base_shaped_x + force_width * 0.5 {
                let forced_x = glyph_pos * force_width;
                if (shaped_x - forced_x).abs() > px(1.) {
                    position.x = forced_x;
                }
                last_base_shaped_x = shaped_x;
                last_base_actual_x = position.x;
                glyph_pos += 1;
            } else {
                position.x = last_base_actual_x + (shaped_x - last_base_shaped_x);
            }
        }
    }
}

/// A run of text with a single font.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
#[expect(missing_docs)]
pub struct FontRun {
    pub len: usize,
    pub font_id: FontId,
}

trait AsCacheKeyRef {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_>;
}

#[derive(Clone, Debug, Eq)]
struct CacheKey {
    text: SharedString,
    font_size: Pixels,
    letter_spacing: Pixels,
    runs: SmallVec<[FontRun; 1]>,
    wrap_width: Option<Pixels>,
    max_lines: Option<usize>,
    force_width: Option<Pixels>,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
struct CacheKeyRef<'a> {
    text: &'a str,
    font_size: Pixels,
    letter_spacing: Pixels,
    runs: &'a [FontRun],
    wrap_width: Option<Pixels>,
    max_lines: Option<usize>,
    force_width: Option<Pixels>,
}

impl PartialEq for dyn AsCacheKeyRef + '_ {
    fn eq(&self, other: &dyn AsCacheKeyRef) -> bool {
        self.as_cache_key_ref() == other.as_cache_key_ref()
    }
}

impl Eq for dyn AsCacheKeyRef + '_ {}

impl Hash for dyn AsCacheKeyRef + '_ {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_cache_key_ref().hash(state)
    }
}

impl AsCacheKeyRef for CacheKey {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_> {
        CacheKeyRef {
            text: &self.text,
            font_size: self.font_size,
            letter_spacing: self.letter_spacing,
            runs: self.runs.as_slice(),
            wrap_width: self.wrap_width,
            max_lines: self.max_lines,
            force_width: self.force_width,
        }
    }
}

impl PartialEq for CacheKey {
    fn eq(&self, other: &Self) -> bool {
        self.as_cache_key_ref().eq(&other.as_cache_key_ref())
    }
}

impl Hash for CacheKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_cache_key_ref().hash(state);
    }
}

impl<'a> Borrow<dyn AsCacheKeyRef + 'a> for Arc<CacheKey> {
    fn borrow(&self) -> &(dyn AsCacheKeyRef + 'a) {
        self.as_ref() as &dyn AsCacheKeyRef
    }
}

impl AsCacheKeyRef for CacheKeyRef<'_> {
    fn as_cache_key_ref(&self) -> CacheKeyRef<'_> {
        *self
    }
}

/// Focus patch: whether `text` holds a character of a right-to-left block.
fn has_right_to_left(text: &str) -> bool {
    text.chars().any(is_right_to_left)
}

/// Focus patch: a character of the Hebrew, Arabic and other right-to-left blocks.
pub(crate) fn is_right_to_left(c: char) -> bool {
    matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GlyphId, NoopTextSystem, TextRun, TextSystem, WindowTextSystem, font};

    #[test]
    fn shape_line_shares_its_text_with_the_layout_cache() {
        let text_system =
            WindowTextSystem::new(Arc::new(TextSystem::new(Arc::new(NoopTextSystem::new()))));
        // Long enough to be stored on the heap rather than inline.
        let text = SharedString::from("let value = compute_something(argument_one, argument_two);");
        let runs = [TextRun {
            len: text.len(),
            font: font(".ZedMono"),
            ..Default::default()
        }];

        text_system.shape_line(text.clone(), px(14.), &runs, None);
        let state = text_system.line_layout_cache.state.borrow();
        let (key, _) = state.current_frame.lines.iter().next().unwrap();
        assert_eq!(key.text.as_ptr(), text.as_ptr());
    }

    #[test]
    fn layouts_held_outside_the_cache_outlive_frames_that_dont_use_them() {
        let text_system =
            WindowTextSystem::new(Arc::new(TextSystem::new(Arc::new(NoopTextSystem::new()))));
        let shape = |text: &'static str| {
            let runs = [TextRun {
                len: text.len(),
                font: font(".ZedMono"),
                ..Default::default()
            }];
            text_system
                .shape_text(text.into(), px(14.), &runs, Some(px(100.)), None)
                .unwrap()
                .remove(0)
                .layout
        };

        let held = shape("held");
        let dropped = Arc::downgrade(&shape("dropped").unwrapped_layout);
        for _ in 0..3 {
            text_system.finish_frame();
        }

        assert!(Arc::ptr_eq(&shape("held"), &held));
        assert!(dropped.upgrade().is_none());
    }

    fn glyph_at(x: f32, index: usize) -> ShapedGlyph {
        ShapedGlyph {
            id: GlyphId(0),
            position: point(px(x), px(0.)),
            index,
            is_emoji: false,
        }
    }

    #[test]
    fn split_preserves_glyph_order_across_run_joins() {
        for indices in [
            [1, 1, 1, 1],
            [0, 0, 2, 3],
            [3, 1, 1, 0],
            [1, 3, 0, 2],
            [0, 2, 1, 0],
        ] {
            let source: Vec<_> = indices
                .iter()
                .enumerate()
                .map(|(x, &index)| glyph_at(x as f32, index))
                .collect();
            for join in 0..=source.len() {
                let mut glyphs = ShapedGlyphs::from_vec(source[..join].to_vec());
                let mut suffix = source[join..].iter().cloned().collect();
                glyphs.append(&mut suffix);
                assert_eq!(glyphs.order, ShapedGlyphs::from_vec(source.clone()).order);
                assert_eq!(suffix.order, GlyphIndexOrder::Constant);
                for split in 0..=4 {
                    let (left, right) = glyphs.split_at_index(split, px(10.));
                    for (half, is_right) in [(left, false), (right, true)] {
                        assert_eq!(half.order, ShapedGlyphs::from_vec(half.to_vec()).order);
                        let actual = half.iter().map(|g| (g.index, g.position.x));
                        let expected = source
                            .iter()
                            .filter(|g| (g.index >= split) == is_right)
                            .map(|g| {
                                if is_right {
                                    (g.index - split, g.position.x - px(10.))
                                } else {
                                    (g.index, g.position.x)
                                }
                            });
                        assert!(
                            actual.eq(expected),
                            "indices={indices:?}, join={join}, split={split}"
                        );
                    }
                }
            }
        }
    }

    fn make_layout(glyphs: Vec<ShapedGlyph>) -> LineLayout {
        LineLayout {
            font_size: px(16.),
            width: px(100.),
            ascent: px(12.),
            descent: px(4.),
            runs: vec![ShapedRun {
                font_id: FontId(0),
                glyphs: ShapedGlyphs::from_vec(glyphs),
            }],
            len: 0,
        }
    }

    fn glyph_x_positions(layout: &LineLayout) -> Vec<f32> {
        layout.runs[0]
            .glyphs
            .iter()
            .map(|g| f32::from(g.position.x))
            .collect()
    }

    #[test]
    fn test_wrap_preserves_shaped_clusters() {
        let mut layout = make_layout(vec![
            glyph_at(0., 0),
            glyph_at(5., 0),
            glyph_at(10., 3),
            glyph_at(15., 3),
        ]);
        layout.width = px(20.);
        layout.len = "你好".len();
        assert_eq!(
            layout
                .compute_wrap_boundaries_in("你好", px(15.), None, &mut WrapScratch::default())
                .as_slice(),
            &[WrapBoundary {
                run_ix: 0,
                glyph_ix: 2
            }],
        );

        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(10., 0)]);
        layout.width = px(20.);
        layout.len = 1;
        assert!(
            layout
                .compute_wrap_boundaries_in("a", px(10.), None, &mut WrapScratch::default())
                .is_empty()
        );
    }

    #[test]
    fn test_wrap_right_to_left_text() {
        for (text, indices, expected_boundaries) in [
            ("אבג דהו", vec![11, 9, 7, 6, 4, 2, 0], vec![4]),
            ("a אבג b", vec![0, 1, 6, 4, 2, 8, 9], vec![2, 6]),
        ] {
            let mut layout = make_layout(
                indices
                    .iter()
                    .enumerate()
                    .map(|(position, index)| glyph_at(position as f32 * 10., *index))
                    .collect(),
            );
            layout.width = px(indices.len() as f32 * 10.);
            layout.len = text.len();
            assert_eq!(
                layout.compute_wrap_boundaries_in(text, px(40.), None, &mut WrapScratch::default()),
                expected_boundaries
                    .into_iter()
                    .map(|glyph_ix| WrapBoundary {
                        run_ix: 0,
                        glyph_ix
                    })
                    .collect::<SmallVec<[WrapBoundary; 1]>>(),
                "{text:?}",
            );
        }
    }

    #[test]
    fn test_wrap_ignores_breaks_inside_shaped_clusters() {
        let text = "x a-bcde";
        let mut layout = make_layout(
            [0, 1, 2, 5, 6, 7]
                .into_iter()
                .map(|index| glyph_at(index as f32 * 10., index))
                .collect(),
        );
        layout.width = px(80.);
        layout.len = text.len();
        assert_eq!(
            layout
                .compute_wrap_boundaries_in(text, px(60.), None, &mut WrapScratch::default())
                .as_slice(),
            &[WrapBoundary {
                run_ix: 0,
                glyph_ix: 2
            }],
        );
    }

    #[test]
    fn test_force_width_latin_unchanged() {
        let cell_width = px(8.);
        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(8., 1), glyph_at(16., 2)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 8., 16.]);
    }

    #[test]
    fn test_force_width_combining_marks_not_advanced() {
        let cell_width = px(8.);
        // Simulates Thai "กี" — base consonant at x=0, combining vowel also at x=0
        let mut layout = make_layout(vec![
            glyph_at(0., 0), // ก (base)
            glyph_at(0., 3), // ี (combining mark, same x)
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0.]);
    }

    #[test]
    fn test_force_width_base_after_combining_mark() {
        let cell_width = px(8.);
        let mut layout = make_layout(vec![glyph_at(0., 0), glyph_at(0., 3), glyph_at(8., 6)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0., 8.]);
    }

    #[test]
    fn test_force_width_multiple_combining_marks() {
        let cell_width = px(8.);
        // Simulates "ก้" — base + vowel + tone mark (two combining marks stacked)
        let mut layout = make_layout(vec![
            glyph_at(0., 0), // ก (base)
            glyph_at(0., 3), // vowel (combining)
            glyph_at(0., 6), // tone mark (combining)
            glyph_at(8., 9), // next base
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0., 0., 0., 8.]);
    }

    #[test]
    fn test_force_width_corrects_drifted_base_positions() {
        let cell_width = px(8.);
        // Font metrics don't perfectly match cell grid — glyphs drift >1px from cell boundary
        let mut layout = make_layout(vec![
            glyph_at(0.5, 0),  // within 1px tolerance, kept as-is
            glyph_at(10.2, 1), // >1px off from 8.0, corrected
            glyph_at(19.8, 2), // >1px off from 16.0, corrected
        ]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0.5, 8., 16.]);
    }

    #[test]
    fn test_force_width_combining_mark_after_within_tolerance_base() {
        let cell_width = px(8.);
        // Base glyph is within 1px of grid so it keeps its shaped position.
        // The combining mark must align to the base's actual position, not the grid slot.
        let mut layout = make_layout(vec![glyph_at(0.5, 0), glyph_at(0.5, 3)]);

        apply_force_width_to_layout(&mut layout, cell_width);

        let positions = glyph_x_positions(&layout);
        assert_eq!(positions, vec![0.5, 0.5]);
    }

    #[test]
    fn test_wrap_ignores_the_sign_of_a_zero_wrap_width_in_the_cache() {
        let runs = [FontRun {
            len: 2,
            font_id: FontId(1),
        }];

        let cold_cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());
        let cold = cold_cache.layout_wrapped_line("ab", px(0.), px(0.), &runs, Some(px(0.)), None);

        let warm_cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());
        warm_cache.layout_wrapped_line("ab", px(0.), px(0.), &runs, Some(-px(0.)), None);
        let warm = warm_cache.layout_wrapped_line("ab", px(0.), px(0.), &runs, Some(px(0.)), None);

        assert_eq!(warm.wrap_boundaries, cold.wrap_boundaries);
    }

    #[test]
    fn test_wrap_cache_distinguishes_max_lines() {
        let text = "one two three four five six";
        let runs = [FontRun {
            len: text.len(),
            font_id: FontId(1),
        }];
        let cache = LineLayoutCache::new(Arc::new(NoopTextSystem::new()), Arc::default());

        let unclamped =
            cache.layout_wrapped_line(text, px(14.), px(0.), &runs, Some(px(50.)), None);
        assert!(unclamped.wrap_boundaries.len() > 1);

        let clamped =
            cache.layout_wrapped_line(text, px(14.), px(0.), &runs, Some(px(50.)), Some(1));
        assert!(clamped.wrap_boundaries.is_empty());
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;
    use crate::{
        Bounds, DevicePixels, Font, FontMetrics, GlyphId, NoopTextSystem, PlatformTextSystem,
        RenderGlyphParams, Result, TextRenderingMode,
    };
    use std::borrow::Cow;

    fn shaped(text: &str, glyphs: &[(usize, f32)], width: f32) -> LineLayout {
        LineLayout {
            font_size: px(16.),
            width: px(width),
            ascent: px(12.),
            descent: px(4.),
            runs: vec![ShapedRun {
                font_id: FontId(0),
                glyphs: glyphs
                    .iter()
                    .map(|&(index, x)| ShapedGlyph {
                        id: GlyphId(1),
                        position: point(px(x), px(0.)),
                        index,
                        is_emoji: false,
                    })
                    .collect(),
            }],
            len: text.len(),
        }
    }

    fn xs(layout: &LineLayout) -> Vec<f32> {
        layout
            .runs
            .iter()
            .flat_map(|run| run.glyphs.iter())
            .map(|g| f32::from(g.position.x))
            .collect()
    }

    fn sora() -> LineLayout {
        shaped("Sora", &[(0, 0.), (1, 10.), (2, 20.), (3, 30.)], 40.)
    }

    #[test]
    fn without_tracking_the_line_is_unchanged() {
        let mut line = sora();
        line.apply_letter_spacing("Sora", Pixels::ZERO);
        assert_eq!(xs(&line), vec![0., 10., 20., 30.]);
        assert_eq!(line.width, px(40.));
        assert_eq!(line.x_for_index(2), px(20.));
        assert_eq!(line.x_for_index(4), px(40.));
        assert_eq!(line.closest_index_for_x(px(14.)), 1);
        assert_eq!(line.closest_index_for_x(px(16.)), 2);
        assert_eq!(line.index_for_x(px(29.)), Some(2));
    }

    #[test]
    fn tracking_moves_each_character_and_narrows_the_line() {
        let mut line = sora();
        line.apply_letter_spacing("Sora", px(-1.));
        assert_eq!(xs(&line), vec![0., 9., 18., 27.]);
        assert_eq!(
            line.width,
            px(37.),
            "three gaps, none after the last character"
        );
        assert_eq!(line.x_for_index(2), px(18.));
        assert_eq!(line.x_for_index(4), px(37.));
        assert_eq!(line.closest_index_for_x(px(13.)), 1);
        assert_eq!(line.closest_index_for_x(px(14.)), 2);
        assert_eq!(line.closest_index_for_x(px(36.)), 4);
        assert_eq!(line.index_for_x(px(26.5)), Some(2));
        assert_eq!(line.index_for_x(px(27.)), Some(3));
        assert_eq!(line.index_for_x(px(37.)), None);
    }

    #[test]
    fn tracking_moves_the_wrap_boundary_with_the_glyphs() {
        let text = "ab cd";
        let glyphs = [(0, 0.), (1, 10.), (2, 20.), (3, 30.), (4, 40.)];
        let plain = shaped(text, &glyphs, 50.);
        assert_eq!(plain.compute_wrap_boundaries(text, px(45.), None).len(), 1);
        let mut tight = shaped(text, &glyphs, 50.);
        tight.apply_letter_spacing(text, px(-1.5));
        assert_eq!(tight.width, px(44.));
        assert!(
            tight
                .compute_wrap_boundaries(text, px(45.), None)
                .is_empty(),
            "the tracked line fits in 45"
        );
        let boundaries = tight.compute_wrap_boundaries(text, px(30.), None);
        assert_eq!(boundaries.len(), 1);
        assert_eq!((boundaries[0].run_ix, boundaries[0].glyph_ix), (0, 3));

        let wrapped = WrappedLineLayout {
            unwrapped_layout: Arc::new(tight),
            wrap_boundaries: boundaries,
            wrap_width: Some(px(30.)),
        };
        let line_height = px(20.);
        assert_eq!(
            wrapped.position_for_index(3, line_height),
            Some(point(px(25.5), px(0.))),
            "after the space that ends the first line"
        );
        assert_eq!(
            wrapped.position_for_index(4, line_height),
            Some(point(px(34. - 25.5), px(20.)))
        );
        assert_eq!(
            wrapped.position_for_index(5, line_height),
            Some(point(px(44. - 25.5), px(20.)))
        );
        assert_eq!(
            wrapped.index_for_position(point(px(9.), px(25.)), line_height),
            Ok(4)
        );
        assert_eq!(
            wrapped.closest_index_for_position(point(px(3.), px(5.)), line_height),
            Ok(0)
        );
    }

    #[test]
    fn the_wrap_of_a_shaped_line_does_not_start_with_closing_punctuation() {
        let text = "aa (bb), cc";
        let glyphs: Vec<(usize, f32)> = (0..text.len()).map(|i| (i, i as f32 * 10.)).collect();
        let line = shaped(text, &glyphs, 110.);
        let boundaries: Vec<(usize, usize)> = line
            .compute_wrap_boundaries(text, px(70.), None)
            .iter()
            .map(|b| (b.run_ix, b.glyph_ix))
            .collect();
        assert_eq!(
            boundaries,
            vec![(0, 3), (0, 9)],
            "before the opening bracket and before the last word, not before ')' or ','"
        );
    }

    #[test]
    fn arabic_takes_no_tracking() {
        let text = "مرحبا";
        let glyphs = [(8, 0.), (6, 10.), (4, 20.), (2, 30.), (0, 40.)];
        let mut line = shaped(text, &glyphs, 50.);
        line.apply_letter_spacing(text, px(-1.));
        assert_eq!(xs(&line), vec![0., 10., 20., 30., 40.]);
        assert_eq!(line.width, px(50.));
    }

    #[test]
    fn latin_beside_arabic_keeps_its_tracking_alone() {
        let text = "ab مر";
        let glyphs = [(0, 0.), (1, 10.), (2, 20.), (5, 30.), (3, 40.)];
        let mut line = shaped(text, &glyphs, 50.);
        line.apply_letter_spacing(text, px(-1.));
        assert_eq!(xs(&line), vec![0., 9., 18., 28., 38.]);
        assert_eq!(line.width, px(48.));
    }

    #[test]
    fn the_glyphs_of_one_character_stay_together() {
        let text = "e\u{301}x";
        let glyphs = [(0, 0.), (0, 2.), (3, 10.)];
        let mut line = shaped(text, &glyphs, 20.);
        line.apply_letter_spacing(text, px(-1.));
        assert_eq!(xs(&line), vec![0., 2., 9.]);
        assert_eq!(line.width, px(19.));
        assert_eq!(line.x_for_index(3), px(9.));
    }

    /// Shapes like a bidirectional shaper with a monospaced font: every cluster 10 px wide,
    /// combining marks on their base, glyphs in screen order, right-to-left runs reversed,
    /// the paragraph direction from its first strong character.
    struct BidiTextSystem(NoopTextSystem);

    fn is_mark(c: char) -> bool {
        matches!(c, '\u{0300}'..='\u{036F}' | '\u{064B}'..='\u{065F}')
    }

    fn strong(c: char) -> Option<bool> {
        if is_right_to_left(c) {
            Some(true)
        } else if c.is_alphanumeric() {
            Some(false)
        } else {
            None
        }
    }

    impl PlatformTextSystem for BidiTextSystem {
        fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
            self.0.add_fonts(fonts)
        }

        fn all_font_names(&self) -> Vec<String> {
            self.0.all_font_names()
        }

        fn font_id(&self, descriptor: &Font) -> Result<FontId> {
            self.0.font_id(descriptor)
        }

        fn font_metrics(&self, font_id: FontId) -> FontMetrics {
            self.0.font_metrics(font_id)
        }

        fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
            self.0.typographic_bounds(font_id, glyph_id)
        }

        fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
            self.0.advance(font_id, glyph_id)
        }

        fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
            self.0.glyph_for_char(font_id, ch)
        }

        fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
            self.0.glyph_raster_bounds(params)
        }

        fn rasterize_glyph(
            &self,
            params: &RenderGlyphParams,
            raster_bounds: Bounds<DevicePixels>,
        ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
            self.0.rasterize_glyph(params, raster_bounds)
        }

        fn recommended_rendering_mode(
            &self,
            font_id: FontId,
            font_size: Pixels,
        ) -> TextRenderingMode {
            self.0.recommended_rendering_mode(font_id, font_size)
        }

        fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
            let mut clusters: Vec<(usize, Vec<char>)> = Vec::new();
            for (ix, c) in text.char_indices() {
                match clusters.last_mut() {
                    Some((_, chars)) if is_mark(c) => chars.push(c),
                    _ => clusters.push((ix, vec![c])),
                }
            }
            let paragraph_rtl = clusters
                .iter()
                .find_map(|(_, chars)| strong(chars[0]))
                .unwrap_or(false);
            let rtl: Vec<bool> = (0..clusters.len())
                .map(|k| {
                    strong(clusters[k].1[0]).unwrap_or_else(|| {
                        let before = clusters[..k].iter().rev().find_map(|(_, c)| strong(c[0]));
                        let after = clusters[k + 1..].iter().find_map(|(_, c)| strong(c[0]));
                        if before == after {
                            before.unwrap_or(paragraph_rtl)
                        } else {
                            paragraph_rtl
                        }
                    })
                })
                .collect();
            let mut levels: Vec<(bool, Vec<usize>)> = Vec::new();
            for (k, &cluster_rtl) in rtl.iter().enumerate() {
                match levels.last_mut() {
                    Some((level_rtl, members)) if *level_rtl == cluster_rtl => members.push(k),
                    _ => levels.push((cluster_rtl, vec![k])),
                }
            }
            if paragraph_rtl {
                levels.reverse();
            }
            let mut glyphs = ShapedGlyphs::default();
            let mut x = px(0.);
            for (level_rtl, mut members) in levels {
                if level_rtl {
                    members.reverse();
                }
                for k in members {
                    let (index, chars) = &clusters[k];
                    for _ in chars {
                        glyphs.push(ShapedGlyph {
                            id: GlyphId(1),
                            position: point(x, px(0.)),
                            index: *index,
                            is_emoji: false,
                        });
                    }
                    x += px(10.);
                }
            }
            LineLayout {
                font_size,
                width: x,
                ascent: px(12.),
                descent: px(4.),
                runs: vec![ShapedRun {
                    font_id: runs.first().map_or(FontId(0), |run| run.font_id),
                    glyphs,
                }],
                len: text.len(),
            }
        }
    }

    fn bidi_cache() -> LineLayoutCache {
        LineLayoutCache::new(Arc::new(BidiTextSystem(NoopTextSystem)), Arc::default())
    }

    fn wrap(
        cache: &LineLayoutCache,
        text: &str,
        wrap_width: Option<f32>,
        max_lines: Option<usize>,
    ) -> Arc<WrappedLineLayout> {
        let runs = [FontRun {
            len: text.len(),
            font_id: FontId(1),
        }];
        cache.layout_wrapped_line(text, px(16.), px(0.), &runs, wrap_width.map(px), max_lines)
    }

    fn line_indices(layout: &WrappedLineLayout) -> Vec<Vec<usize>> {
        layout
            .caret_lines()
            .iter()
            .map(|line| line.glyphs.iter().map(|glyph| glyph.index).collect())
            .collect()
    }

    #[test]
    fn an_arabic_paragraph_wraps_in_reading_order() {
        let text = "واحد اثنان ثلاثة أربعة";
        let cache = bidi_cache();
        let layout = wrap(&cache, text, Some(120.), None);
        let lines = layout.caret_lines();
        assert_eq!(
            lines
                .iter()
                .map(|line| line.bytes.clone())
                .collect::<Vec<_>>(),
            vec![0..20, 20..text.len()],
            "the first two words on the first line, the next two on the second"
        );
        assert_eq!(
            line_indices(&layout),
            vec![
                vec![19, 17, 15, 13, 11, 9, 8, 6, 4, 2, 0],
                vec![39, 37, 35, 33, 31, 30, 28, 26, 24, 22, 20],
            ],
            "each line in screen order, its first character on the right"
        );
        assert_eq!(layout.unwrapped_layout.width, px(220.));
        assert_eq!((lines[1].start_x, lines[1].end_x), (px(110.), px(220.)));

        let line_height = px(20.);
        assert_eq!(
            layout.position_for_index(0, line_height),
            Some(point(px(110.), px(0.)))
        );
        assert_eq!(
            layout.position_for_index(22, line_height),
            Some(point(px(100.), px(20.)))
        );
        assert_eq!(
            layout.index_for_position(point(px(105.), px(25.)), line_height),
            Ok(20)
        );
    }

    #[test]
    fn an_arabic_word_is_never_cut_between_its_letters() {
        let text = "الملاحظات المهمة جدا";
        let cache = bidi_cache();
        for wrap_width in [100., 110., 120., 150., 170.] {
            let layout = wrap(&cache, text, Some(wrap_width), None);
            let starts: Vec<usize> = layout
                .caret_lines()
                .iter()
                .skip(1)
                .map(|line| line.bytes.start)
                .collect();
            for start in &starts {
                assert!(
                    text[..*start].ends_with(' '),
                    "width {wrap_width}: a line starts inside a word at {start}"
                );
            }
        }
    }

    #[test]
    fn an_overlong_word_is_cut_between_clusters() {
        let text = "\u{628}\u{64E}\u{628}\u{64E}\u{628}\u{64E}\u{628}\u{64E}";
        let cache = bidi_cache();
        let layout = wrap(&cache, text, Some(25.), None);
        let lines = layout.caret_lines();
        assert_eq!(
            lines
                .iter()
                .map(|line| line.bytes.clone())
                .collect::<Vec<_>>(),
            vec![0..8, 8..16],
            "a base keeps its mark"
        );
    }

    #[test]
    fn a_clamped_arabic_paragraph_keeps_its_last_line_whole() {
        let text = "واحد اثنان ثلاثة أربعة";
        let cache = bidi_cache();
        let layout = wrap(&cache, text, Some(60.), Some(2));
        assert_eq!(layout.wrap_boundaries.len(), 1);
        assert_eq!(layout.caret_lines()[1].bytes, 9..text.len());
        let unwrapped = wrap(&cache, text, None, None);
        assert!(unwrapped.wrap_boundaries.is_empty());
        assert_eq!(
            line_indices(&unwrapped)[0][..5],
            [39, 37, 35, 33, 31],
            "unwrapped, still in screen order"
        );
    }

    #[test]
    fn latin_inside_an_arabic_paragraph_stays_with_its_line() {
        let text = "مرحبا Focus عالم";
        let cache = bidi_cache();
        let layout = wrap(&cache, text, Some(120.), None);
        let lines = layout.caret_lines();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].bytes, 0..17);
        assert_eq!(
            line_indices(&layout)[0],
            vec![16, 11, 12, 13, 14, 15, 10, 8, 6, 4, 2, 0],
            "the Latin word left to right, left of the Arabic one"
        );
    }

    #[test]
    fn left_to_right_text_keeps_the_upstream_wrap() {
        let text = "one two three four";
        let cache = bidi_cache();
        let layout = wrap(&cache, text, Some(80.), None);
        let shaped = BidiTextSystem(NoopTextSystem).layout_line(
            text,
            px(16.),
            &[FontRun {
                len: text.len(),
                font_id: FontId(1),
            }],
        );
        assert_eq!(
            layout.wrap_boundaries,
            shaped.compute_wrap_boundaries(text, px(80.), None)
        );
    }

    #[test]
    fn letter_spacing_is_part_of_the_cache_key() {
        let cache = bidi_cache();
        let runs = [FontRun {
            len: 3,
            font_id: FontId(1),
        }];
        let plain = cache.layout_line("abc", px(16.), px(0.), &runs, None);
        let spaced = cache.layout_line("abc", px(16.), px(2.), &runs, None);
        assert_eq!(plain.width, px(30.));
        assert_eq!(spaced.width, px(34.));
        assert_eq!(xs(&spaced), vec![0., 12., 24.]);
        let wrapped = cache.layout_wrapped_line("abc", px(16.), px(2.), &runs, None, None);
        assert_eq!(wrapped.unwrapped_layout.width, px(34.));
    }
}
