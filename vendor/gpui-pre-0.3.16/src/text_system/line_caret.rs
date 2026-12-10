//! Focus: caret positions and hit testing that hold for right-to-left text and for aligned
//! lines (see FOCUS-PATCHES.md).
//!
//! The glyphs of a shaped line come in visual order. In a right-to-left run their byte
//! indices decrease from left to right, so the caret before a character sits on its
//! right edge, and the glyph of a line's first character is not its leftmost one. A
//! wrapped right-to-left line is laid out line after line, end to end
//! (`LineLayoutCache::wrap_logically`): each visual line holds a range of bytes in logical
//! order, which its glyph indices give.

use std::ops::Range;

use super::{LineLayout, WrappedLineLayout};
use crate::{Pixels, Point, TextAlign, point, px};

/// A glyph as the caret sees it: the byte index of its character and its left edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CaretGlyph {
    /// Byte index of the glyph's character.
    pub index: usize,
    /// Left edge of the glyph.
    pub x: Pixels,
}

/// One visual line: its glyphs in visual order, its left and right edges in the unwrapped
/// layout, and its bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct CaretLine {
    /// The glyphs, in visual order.
    pub glyphs: Vec<CaretGlyph>,
    /// Left edge of the line.
    pub start_x: Pixels,
    /// Right edge of the line.
    pub end_x: Pixels,
    /// Bytes of the line, in logical order.
    pub bytes: Range<usize>,
}

impl CaretLine {
    /// Width of the line.
    pub fn width(&self) -> Pixels {
        self.end_x - self.start_x
    }

    /// Byte indices of the line's characters, sorted, each once.
    fn indices(&self) -> Vec<usize> {
        let mut indices: Vec<usize> = self.glyphs.iter().map(|g| g.index).collect();
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    /// The glyphs of the character at visual position `p`: from its first to its last
    /// glyph in visual order (a base and its marks share an index).
    fn cluster(&self, p: usize) -> Range<usize> {
        let index = self.glyphs[p].index;
        let mut start = p;
        while start > 0 && self.glyphs[start - 1].index == index {
            start -= 1;
        }
        let mut end = p + 1;
        while end < self.glyphs.len() && self.glyphs[end].index == index {
            end += 1;
        }
        start..end
    }

    fn left(&self, cluster: &Range<usize>) -> Pixels {
        self.glyphs[cluster.start].x
    }

    fn right(&self, cluster: &Range<usize>) -> Pixels {
        self.glyphs.get(cluster.end).map_or(self.end_x, |g| g.x)
    }

    /// The character drawn at `cluster` reads right to left: a visual neighbour is its
    /// logical neighbour on the other side. A character alone between two of the other
    /// direction cannot tell, and counts as left to right.
    fn rtl(&self, cluster: &Range<usize>, indices: &[usize]) -> bool {
        let index = self.glyphs[cluster.start].index;
        let at = indices.partition_point(|&i| i < index);
        let previous = at.checked_sub(1).map(|i| indices[i]);
        let next = indices.get(at + 1).copied();
        let right = self.glyphs.get(cluster.end).map(|g| g.index);
        let left = cluster.start.checked_sub(1).map(|p| self.glyphs[p].index);
        if right.is_some() && right == next {
            return false;
        }
        if right.is_some() && right == previous {
            return true;
        }
        if left.is_some() && left == previous {
            return false;
        }
        left.is_some() && left == next
    }

    /// x of the caret before byte `index`, in the unwrapped layout.
    pub fn caret_x(&self, index: usize) -> Pixels {
        if self.glyphs.is_empty() {
            return self.start_x;
        }
        let indices = self.indices();
        if index < self.bytes.end
            && let Some(p) = self.glyphs.iter().position(|g| g.index == index)
        {
            let cluster = self.cluster(p);
            return if self.rtl(&cluster, &indices) {
                self.right(&cluster)
            } else {
                self.left(&cluster)
            };
        }
        // After the character before `index`: the end of the line, or inside a cluster.
        let before = self
            .glyphs
            .iter()
            .enumerate()
            .filter(|(_, g)| g.index < index)
            .max_by_key(|(p, g)| (g.index, usize::MAX - p));
        match before {
            Some((p, _)) => {
                let cluster = self.cluster(p);
                if self.rtl(&cluster, &indices) {
                    self.left(&cluster)
                } else {
                    self.right(&cluster)
                }
            }
            None => self.start_x,
        }
    }

    /// The character boundary closest to `x`, in the unwrapped layout.
    pub fn caret_index(&self, x: Pixels) -> usize {
        if self.glyphs.is_empty() {
            return self.bytes.start;
        }
        let indices = self.indices();
        let p = self.glyphs.iter().rposition(|g| g.x <= x).unwrap_or(0);
        let cluster = self.cluster(p);
        let index = self.glyphs[p].index;
        let after = indices
            .get(indices.partition_point(|&i| i <= index))
            .copied()
            .unwrap_or(self.bytes.end);
        let middle = (self.left(&cluster) + self.right(&cluster)) / 2.;
        let left_half = x < middle;
        if self.rtl(&cluster, &indices) == left_half {
            after
        } else {
            index
        }
    }

    /// Left edge of the line on screen, from the origin of the text, as `paint_line`
    /// aligns it in `align_width`.
    pub fn aligned_left(&self, align: TextAlign, align_width: Pixels) -> Pixels {
        match align {
            TextAlign::Left => px(0.),
            TextAlign::Center => (align_width - self.width()) / 2.,
            TextAlign::Right => align_width - self.width(),
        }
    }
}

impl LineLayout {
    /// The whole line as one visual line.
    pub fn caret_line(&self) -> CaretLine {
        CaretLine {
            glyphs: self
                .runs
                .iter()
                .flat_map(|run| run.glyphs.iter())
                .map(|g| CaretGlyph {
                    index: g.index,
                    x: g.position.x,
                })
                .collect(),
            start_x: px(0.),
            end_x: self.width,
            bytes: 0..self.len,
        }
    }
}

impl WrappedLineLayout {
    /// The visual lines, top to bottom. Their bytes are consecutive: each starts at the
    /// smallest index of its glyphs.
    pub fn caret_lines(&self) -> Vec<CaretLine> {
        let layout = &self.unwrapped_layout;
        let mut lines: Vec<CaretLine> = Vec::with_capacity(self.wrap_boundaries.len() + 1);
        let mut current = Vec::new();
        let mut boundaries = self.wrap_boundaries.iter().peekable();
        for (run_ix, run) in layout.runs.iter().enumerate() {
            for (glyph_ix, glyph) in run.glyphs.iter().enumerate() {
                if boundaries
                    .peek()
                    .is_some_and(|b| b.run_ix == run_ix && b.glyph_ix == glyph_ix)
                {
                    boundaries.next();
                    lines.push(CaretLine {
                        glyphs: std::mem::take(&mut current),
                        start_x: px(0.),
                        end_x: glyph.position.x,
                        bytes: 0..0,
                    });
                }
                current.push(CaretGlyph {
                    index: glyph.index,
                    x: glyph.position.x,
                });
            }
        }
        lines.push(CaretLine {
            glyphs: current,
            start_x: px(0.),
            end_x: layout.width,
            bytes: 0..0,
        });
        let mut start_x = px(0.);
        for line in &mut lines {
            line.start_x = line.glyphs.first().map_or(start_x, |g| g.x).min(line.end_x);
            start_x = line.end_x;
        }
        let starts: Vec<Option<usize>> = lines
            .iter()
            .map(|line| line.glyphs.iter().map(|g| g.index).min())
            .collect();
        let mut end = layout.len;
        for k in (0..lines.len()).rev() {
            let start = if k == 0 { 0 } else { starts[k].unwrap_or(end) };
            lines[k].bytes = start.min(end)..end;
            end = start.min(end);
        }
        lines
    }

    /// The visual line that draws byte `index`; at the end of a line, that line rather than
    /// the start of the next.
    fn caret_line_of(lines: &[CaretLine], index: usize) -> usize {
        lines
            .iter()
            .position(|line| {
                index < line.bytes.end || (index == line.bytes.end && index > line.bytes.start)
            })
            .unwrap_or(lines.len().saturating_sub(1))
    }

    /// The caret before byte `index`: x from the left edge of its visual line, y the top
    /// of that line.
    pub fn caret_position(&self, index: usize, line_height: Pixels) -> Point<Pixels> {
        self.caret_position_aligned(index, line_height, TextAlign::Left, px(0.))
    }

    /// [`Self::caret_position`] with each visual line aligned in `align_width` as
    /// `paint_line` aligns it: x from the origin of the text.
    pub fn caret_position_aligned(
        &self,
        index: usize,
        line_height: Pixels,
        align: TextAlign,
        align_width: Pixels,
    ) -> Point<Pixels> {
        let lines = self.caret_lines();
        let k = Self::caret_line_of(&lines, index);
        let line = &lines[k];
        point(
            line.aligned_left(align, align_width) + line.caret_x(index) - line.start_x,
            line_height * k as f32,
        )
    }

    /// The character boundary closest to `position` (from the origin of the text), each
    /// visual line aligned in `align_width` as `paint_line` aligns it.
    pub fn caret_index_aligned(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
        align: TextAlign,
        align_width: Pixels,
    ) -> usize {
        let lines = self.caret_lines();
        let k = ((position.y / line_height).floor().max(0.) as usize).min(lines.len() - 1);
        let line = &lines[k];
        line.caret_index(position.x - line.aligned_left(align, align_width) + line.start_x)
    }

    /// [`Self::index_for_position`] with each visual line aligned in `align_width` as
    /// `paint_line` aligns it.
    pub fn index_for_position_aligned(
        &self,
        position: Point<Pixels>,
        line_height: Pixels,
        align: TextAlign,
        align_width: Pixels,
    ) -> Result<usize, usize> {
        let lines = self.caret_lines();
        let k = ((position.y / line_height).floor().max(0.) as usize).min(lines.len() - 1);
        let shift = lines[k].aligned_left(align, align_width);
        self.index_for_position(point(position.x - shift, position.y), line_height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FontId, GlyphId, ShapedGlyph, ShapedRun, WrapBoundary};
    use smallvec::smallvec;
    use std::sync::Arc;

    fn line(glyphs: &[(usize, f32)], end: f32, bytes: Range<usize>) -> CaretLine {
        CaretLine {
            glyphs: glyphs
                .iter()
                .map(|&(index, x)| CaretGlyph { index, x: px(x) })
                .collect(),
            start_x: px(0.),
            end_x: px(end),
            bytes,
        }
    }

    fn layout(glyphs: &[(usize, f32)], width: f32, len: usize) -> LineLayout {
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
            len,
        }
    }

    #[test]
    fn left_to_right_carets_sit_on_the_left_edge() {
        let l = line(&[(0, 0.), (1, 10.), (2, 20.)], 30., 0..3);
        assert_eq!(l.caret_x(0), px(0.));
        assert_eq!(l.caret_x(1), px(10.));
        assert_eq!(l.caret_x(3), px(30.));
        assert_eq!(l.caret_index(px(14.)), 1);
        assert_eq!(l.caret_index(px(16.)), 2);
        assert_eq!(l.caret_index(px(40.)), 3);
    }

    #[test]
    fn right_to_left_carets_sit_on_the_right_edge() {
        let l = line(&[(2, 0.), (1, 10.), (0, 20.)], 30., 0..3);
        assert_eq!(
            l.caret_x(0),
            px(30.),
            "before the first character, on its right"
        );
        assert_eq!(l.caret_x(1), px(20.));
        assert_eq!(l.caret_x(2), px(10.));
        assert_eq!(l.caret_x(3), px(0.), "the end of the text, on the left");
        assert_eq!(l.caret_index(px(29.)), 0);
        assert_eq!(l.caret_index(px(21.)), 1);
        assert_eq!(l.caret_index(px(1.)), 3);
    }

    #[test]
    fn a_latin_word_in_an_arabic_line_reads_left_to_right() {
        let l = line(
            &[
                (6, 0.),
                (5, 10.),
                (3, 20.),
                (4, 30.),
                (2, 40.),
                (1, 50.),
                (0, 60.),
            ],
            70.,
            0..7,
        );
        assert_eq!(l.caret_x(0), px(70.));
        assert_eq!(l.caret_x(1), px(60.));
        assert_eq!(l.caret_x(3), px(20.), "before x, on its left");
        assert_eq!(l.caret_x(4), px(30.));
        assert_eq!(l.caret_x(7), px(0.));
        assert_eq!(l.caret_index(px(24.)), 3);
        assert_eq!(l.caret_index(px(36.)), 5, "after y");
    }

    #[test]
    fn aligned_lines_start_where_paint_puts_them() {
        let l = line(&[(0, 0.), (1, 10.), (2, 20.)], 30., 0..3);
        assert_eq!(l.aligned_left(TextAlign::Left, px(100.)), px(0.));
        assert_eq!(l.aligned_left(TextAlign::Right, px(100.)), px(70.));
        assert_eq!(l.aligned_left(TextAlign::Center, px(100.)), px(35.));
    }

    #[test]
    fn each_index_of_a_right_to_left_run_has_its_own_caret() {
        let text = "مرحبا";
        let shaped = layout(
            &[(8, 0.), (6, 10.), (4, 20.), (2, 30.), (0, 40.)],
            50.,
            text.len(),
        );
        let carets: Vec<f32> = (0..=text.len())
            .step_by(2)
            .map(|index| f32::from(shaped.x_for_index(index)))
            .collect();
        assert_eq!(carets, vec![50., 40., 30., 20., 10., 0.]);
        for (x, index) in [(49., 0), (41., 2), (36., 2), (34., 4), (21., 6), (1., 10)] {
            assert_eq!(shaped.closest_index_for_x(px(x)), index, "x {x}");
        }
    }

    #[test]
    fn a_right_aligned_line_is_hit_where_it_is_painted() {
        let wrapped = WrappedLineLayout {
            unwrapped_layout: Arc::new(layout(&[(0, 0.), (1, 10.), (2, 20.)], 30., 3)),
            wrap_boundaries: smallvec![],
            wrap_width: Some(px(100.)),
        };
        let line_height = px(20.);
        let right =
            |index| wrapped.caret_position_aligned(index, line_height, TextAlign::Right, px(100.));
        assert_eq!(right(0), point(px(70.), px(0.)));
        assert_eq!(right(3), point(px(100.), px(0.)));
        assert_eq!(
            wrapped.caret_position_aligned(1, line_height, TextAlign::Center, px(100.)),
            point(px(45.), px(0.))
        );
        let hit = |x: f32| {
            wrapped.index_for_position_aligned(
                point(px(x), px(5.)),
                line_height,
                TextAlign::Right,
                px(100.),
            )
        };
        assert_eq!(hit(5.), Err(0), "left of the text");
        assert_eq!(hit(75.), Ok(0));
        assert_eq!(hit(85.), Ok(1));
        assert_eq!(hit(99.), Ok(2));
        let closest = |x: f32| {
            wrapped.caret_index_aligned(
                point(px(x), px(5.)),
                line_height,
                TextAlign::Right,
                px(100.),
            )
        };
        assert_eq!(closest(74.), 0);
        assert_eq!(closest(76.), 1);
        assert_eq!(closest(99.), 3);
    }

    #[test]
    fn wrapped_right_to_left_lines_hold_consecutive_bytes() {
        let wrapped = WrappedLineLayout {
            unwrapped_layout: Arc::new(layout(
                &[(4, 0.), (2, 10.), (0, 20.), (10, 30.), (8, 40.), (6, 50.)],
                60.,
                12,
            )),
            wrap_boundaries: smallvec![WrapBoundary {
                run_ix: 0,
                glyph_ix: 3
            }],
            wrap_width: Some(px(30.)),
        };
        let lines = wrapped.caret_lines();
        assert_eq!(lines.len(), 2);
        assert_eq!(
            (lines[0].bytes.clone(), lines[1].bytes.clone()),
            (0..6, 6..12)
        );
        assert_eq!((lines[1].start_x, lines[1].end_x), (px(30.), px(60.)));
        let line_height = px(20.);
        assert_eq!(
            wrapped.position_for_index(0, line_height),
            Some(point(px(30.), px(0.)))
        );
        assert_eq!(
            wrapped.position_for_index(6, line_height),
            Some(point(px(0.), px(0.))),
            "the end of the first line, on its left"
        );
        assert_eq!(
            wrapped.position_for_index(8, line_height),
            Some(point(px(20.), px(20.)))
        );
        assert_eq!(wrapped.position_for_index(13, line_height), None);
        assert_eq!(
            wrapped.index_for_position(point(px(25.), px(25.)), line_height),
            Ok(6)
        );
        assert_eq!(
            wrapped.closest_index_for_position(point(px(29.), px(25.)), line_height),
            Ok(6)
        );
        assert_eq!(
            wrapped.index_for_position(point(px(45.), px(25.)), line_height),
            Err(6)
        );
    }
}
