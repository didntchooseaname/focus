use rayon::prelude::*;

use crate::store::Store;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ranked {
    pub key: String,
    pub score: f32,
    pub start: u32,
    pub end: u32,
}

pub(crate) fn best(store: &Store, query: &[f32], limit: usize) -> Vec<Ranked> {
    if query.len() != store.dimensions || limit == 0 {
        return Vec::new();
    }
    let mut ranked: Vec<Ranked> = store
        .entries
        .par_iter()
        .filter_map(|(key, entry)| {
            let (passage, score) = entry
                .passages
                .iter()
                .map(|p| (p, p.score(query)))
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.start.cmp(&a.0.start)))?;
            (score > 0.0).then(|| Ranked {
                key: key.clone(),
                score,
                start: passage.start,
                end: passage.end,
            })
        })
        .collect();
    ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.key.cmp(&b.key)));
    ranked.truncate(limit);
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{Entry, Passage, Stamp, normalized, quantize};
    use std::time::UNIX_EPOCH;

    fn passage(start: u32, vector: &[f32]) -> Passage {
        let (scale, values) = quantize(vector).unwrap();
        Passage {
            start,
            end: start + 1,
            scale,
            values,
        }
    }

    fn store(notes: &[(&str, Vec<Passage>)]) -> Store {
        let mut store = Store::new("m");
        store.dimensions = 3;
        for (key, passages) in notes {
            store.entries.insert(
                key.to_string(),
                Entry {
                    stamp: Stamp {
                        size: 0,
                        modified: UNIX_EPOCH,
                    },
                    hash: 0,
                    passages: passages.clone(),
                },
            );
        }
        store
    }

    #[test]
    fn notes_are_ranked_by_their_best_passage_and_appear_once() {
        let store = store(&[
            (
                "cats.md",
                vec![passage(0, &[0.1, 1.0, 0.0]), passage(8, &[1.0, 0.05, 0.0])],
            ),
            ("dogs.md", vec![passage(3, &[0.8, 0.6, 0.0])]),
            ("tax.md", vec![passage(1, &[0.0, 0.0, 1.0])]),
            ("against.md", vec![passage(2, &[-1.0, 0.0, 0.0])]),
            ("empty.md", vec![]),
        ]);
        let query = normalized(&[1.0, 0.0, 0.0]).unwrap();
        let ranked = best(&store, &query, 10);
        let order: Vec<(&str, u32)> = ranked.iter().map(|r| (r.key.as_str(), r.start)).collect();
        assert_eq!(order, vec![("cats.md", 8), ("dogs.md", 3)]);
        assert!(ranked[0].score > 0.99 && ranked[1].score < 0.81);
        assert_eq!(ranked[0].end, 9);
        assert_eq!(best(&store, &query, 1).len(), 1);
    }

    #[test]
    fn a_query_of_another_size_or_no_limit_finds_nothing() {
        let store = store(&[("a.md", vec![passage(0, &[1.0, 0.0, 0.0])])]);
        assert!(best(&store, &[1.0, 0.0], 5).is_empty());
        assert!(best(&store, &[1.0, 0.0, 0.0], 0).is_empty());
    }

    #[test]
    fn equal_scores_keep_a_stable_order() {
        let store = store(&[
            ("b.md", vec![passage(0, &[1.0, 0.0, 0.0])]),
            ("a.md", vec![passage(0, &[1.0, 0.0, 0.0])]),
            (
                "c.md",
                vec![passage(4, &[0.0, 1.0, 0.0]), passage(2, &[0.0, 1.0, 0.0])],
            ),
        ]);
        let ranked = best(&store, &[0.6, 0.8, 0.0], 3);
        let keys: Vec<(&str, u32)> = ranked.iter().map(|r| (r.key.as_str(), r.start)).collect();
        assert_eq!(keys, vec![("c.md", 2), ("a.md", 0), ("b.md", 0)]);
    }
}
