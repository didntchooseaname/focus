use std::ops::Range;

use crate::diff::{Op, ops};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Same {
        left: Range<usize>,
        right: Range<usize>,
    },
    Differ {
        left: Range<usize>,
        right: Range<usize>,
    },
}

impl Block {
    pub fn left(&self) -> Range<usize> {
        match self {
            Block::Same { left, .. } | Block::Differ { left, .. } => left.clone(),
        }
    }

    pub fn right(&self) -> Range<usize> {
        match self {
            Block::Same { right, .. } | Block::Differ { right, .. } => right.clone(),
        }
    }

    pub fn differs(&self) -> bool {
        matches!(self, Block::Differ { .. })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Take {
    #[default]
    Left,
    Right,
    Both,
}

impl Take {
    pub fn keeps_left(self) -> bool {
        matches!(self, Take::Left | Take::Both)
    }

    pub fn keeps_right(self) -> bool {
        matches!(self, Take::Right | Take::Both)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sides {
    pub left: Vec<String>,
    pub right: Vec<String>,
    pub blocks: Vec<Block>,
}

impl Sides {
    pub fn new(left: &str, right: &str) -> Sides {
        let left: Vec<&str> = left.split_inclusive('\n').collect();
        let right: Vec<&str> = right.split_inclusive('\n').collect();
        let mut blocks: Vec<Block> = Vec::new();
        let (mut next_left, mut next_right) = (0, 0);
        for op in ops(&left, &right) {
            let Op::Same(i, j) = op else {
                continue;
            };
            if i > next_left || j > next_right {
                blocks.push(Block::Differ {
                    left: next_left..i,
                    right: next_right..j,
                });
            }
            match blocks.last_mut() {
                Some(Block::Same { left, right }) if left.end == i && right.end == j => {
                    left.end += 1;
                    right.end += 1;
                }
                _ => blocks.push(Block::Same {
                    left: i..i + 1,
                    right: j..j + 1,
                }),
            }
            (next_left, next_right) = (i + 1, j + 1);
        }
        if next_left < left.len() || next_right < right.len() {
            blocks.push(Block::Differ {
                left: next_left..left.len(),
                right: next_right..right.len(),
            });
        }
        Sides {
            left: left.into_iter().map(str::to_string).collect(),
            right: right.into_iter().map(str::to_string).collect(),
            blocks,
        }
    }

    pub fn differences(&self) -> usize {
        self.blocks.iter().filter(|b| b.differs()).count()
    }

    pub fn differing(&self) -> impl Iterator<Item = (usize, &Block)> {
        self.blocks.iter().filter(|b| b.differs()).enumerate()
    }

    pub fn merged(&self, takes: &[Take]) -> String {
        let mut out = String::new();
        let mut differing = 0;
        for block in &self.blocks {
            let take = match block {
                Block::Same { .. } => Take::Left,
                Block::Differ { .. } => {
                    differing += 1;
                    takes.get(differing - 1).copied().unwrap_or_default()
                }
            };
            if take.keeps_left() {
                self.left[block.left()].iter().for_each(|l| out.push_str(l));
            }
            if take.keeps_right() {
                let right = &self.right[block.right()];
                if !right.is_empty() && !out.is_empty() && !out.ends_with('\n') {
                    out.push_str(if out.contains("\r\n") { "\r\n" } else { "\n" });
                }
                right.iter().for_each(|l| out.push_str(l));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same(left: Range<usize>, right: Range<usize>) -> Block {
        Block::Same { left, right }
    }

    fn differ(left: Range<usize>, right: Range<usize>) -> Block {
        Block::Differ { left, right }
    }

    #[test]
    fn identical_texts_are_one_same_block() {
        let sides = Sides::new("a\nb\n", "a\nb\n");
        assert_eq!(sides.blocks, [same(0..2, 0..2)]);
        assert_eq!(sides.differences(), 0);
        assert!(Sides::new("", "").blocks.is_empty());
    }

    #[test]
    fn a_changed_line_is_a_block_between_two_same_blocks() {
        let sides = Sides::new("a\nb\nc\nd\n", "a\nB\nc\nd\n");
        assert_eq!(
            sides.blocks,
            [same(0..1, 0..1), differ(1..2, 1..2), same(2..4, 2..4)]
        );
    }

    #[test]
    fn blocks_of_different_lengths_stay_aligned() {
        let sides = Sides::new(
            "title\none\ntwo\nend\nmine\n",
            "title\nuno\nend\ntheirs 1\ntheirs 2\n",
        );
        assert_eq!(
            sides.blocks,
            [
                same(0..1, 0..1),
                differ(1..3, 1..2),
                same(3..4, 2..3),
                differ(4..5, 3..5),
            ]
        );
        assert_eq!(sides.differences(), 2);
        let pairs: Vec<(usize, Range<usize>, Range<usize>)> = sides
            .differing()
            .map(|(n, b)| (n, b.left(), b.right()))
            .collect();
        assert_eq!(pairs, [(0, 1..3, 1..2), (1, 4..5, 3..5)]);
    }

    #[test]
    fn insertions_and_removals_have_an_empty_side() {
        let sides = Sides::new("a\nc\n", "a\nb\nc\n");
        assert_eq!(
            sides.blocks,
            [same(0..1, 0..1), differ(1..1, 1..2), same(1..2, 2..3)]
        );
        let sides = Sides::new("start\na\n", "a\n");
        assert_eq!(sides.blocks, [differ(0..1, 0..0), same(1..2, 0..1)]);
        let sides = Sides::new("", "only\n");
        assert_eq!(sides.blocks, [differ(0..0, 0..1)]);
    }

    #[test]
    fn every_block_covers_both_texts_in_order() {
        let mut seed = 0x51F15EEDu64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        for round in 0..300 {
            let lines = |n: u64, next: &mut dyn FnMut(u64) -> u64| -> String {
                (0..n).map(|_| format!("l{}\n", next(6))).collect()
            };
            let left = lines(next(25), &mut next);
            let right = lines(next(25), &mut next);
            let sides = Sides::new(&left, &right);
            let (mut l, mut r) = (0, 0);
            let mut previous_differs = false;
            for block in &sides.blocks {
                assert_eq!(block.left().start, l, "round {round}");
                assert_eq!(block.right().start, r, "round {round}");
                if let Block::Same { left, right } = block {
                    assert_eq!(sides.left[left.clone()], sides.right[right.clone()]);
                } else {
                    assert!(
                        !previous_differs,
                        "round {round}: two differing blocks touch"
                    );
                    assert!(!block.left().is_empty() || !block.right().is_empty());
                }
                previous_differs = block.differs();
                (l, r) = (block.left().end, block.right().end);
            }
            assert_eq!((l, r), (sides.left.len(), sides.right.len()));
            let all = |take| vec![take; sides.differences()];
            assert_eq!(sides.merged(&all(Take::Left)), left, "round {round}");
            assert_eq!(sides.merged(&all(Take::Right)), right, "round {round}");
        }
    }

    #[test]
    fn each_block_takes_its_own_side() {
        let sides = Sides::new("a\nmine 1\nb\nmine 2\nc\n", "a\ntheirs 1\nb\ntheirs 2\nc\n");
        assert_eq!(sides.differences(), 2);
        assert_eq!(
            sides.merged(&[Take::Right, Take::Left]),
            "a\ntheirs 1\nb\nmine 2\nc\n"
        );
        assert_eq!(
            sides.merged(&[Take::Left, Take::Both]),
            "a\nmine 1\nb\nmine 2\ntheirs 2\nc\n"
        );
        assert_eq!(sides.merged(&[]), "a\nmine 1\nb\nmine 2\nc\n");
    }

    #[test]
    fn both_sides_at_the_end_keep_their_lines_apart() {
        let sides = Sides::new("log\nmine", "log\ntheirs\n");
        assert_eq!(sides.merged(&[Take::Both]), "log\nmine\ntheirs\n");
        let sides = Sides::new("a\r\nmine", "a\r\ntheirs\r\n");
        assert_eq!(sides.merged(&[Take::Both]), "a\r\nmine\r\ntheirs\r\n");
        let sides = Sides::new("", "theirs\n");
        assert_eq!(sides.merged(&[Take::Both]), "theirs\n");
    }
}
