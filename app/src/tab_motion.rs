//! Tabs that widen as they open and narrow as they close, so that their neighbours slide to
//! their new place.

use gpui::{App, Pixels, ScrollHandle, Window};
use gpui_base::motion::TransitionState;

use crate::groups::TabItem;

/// The tabs one strip drew last, in order, with those that are closing.
#[derive(Default)]
pub struct Strip(Vec<Place>);

struct Place {
    item: TabItem,
    open: bool,
    width: Pixels,
    share: TransitionState<f32>,
}

/// One child of the strip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drawn {
    /// A tab, and the share of its width that is open, from 0 to 1.
    Tab(TabItem, f32),
    /// What is left of the width of a closed tab.
    Gap(Pixels),
}

impl Strip {
    /// What to draw for these tabs. The first tabs of a strip are open at once.
    pub fn follow(
        &mut self,
        items: impl IntoIterator<Item = TabItem>,
        scroll: &ScrollHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Vec<Drawn> {
        let policy = focus_kit::fade::slide(cx);
        let mut before = std::mem::take(&mut self.0);
        for (ix, place) in before.iter_mut().enumerate().filter(|(_, p)| p.open) {
            if let Some(bounds) = scroll.bounds_for_item(ix) {
                place.width = bounds.size.width;
            }
        }
        let first = before.is_empty();
        let mut before: Vec<Option<Place>> = before.into_iter().map(Some).collect();
        for item in items {
            let known = before
                .iter_mut()
                .find(|place| place.as_ref().is_some_and(|place| place.item == item))
                .and_then(Option::take);
            self.0.push(known.unwrap_or_else(|| {
                let share = TransitionState::default();
                if !first {
                    share.sample(0., policy.clone(), window, cx);
                }
                Place {
                    item,
                    open: true,
                    width: Pixels::ZERO,
                    share,
                }
            }));
        }
        for (ix, place) in before.into_iter().enumerate() {
            if let Some(place) = place {
                let open = false;
                let ix = ix.min(self.0.len());
                self.0.insert(ix, Place { open, ..place });
            }
        }
        let mut drawn = Vec::with_capacity(self.0.len());
        self.0.retain_mut(|place| {
            let target = if place.open { 1. } else { 0. };
            let share = place.share.sample(target, policy.clone(), window, cx).value;
            if place.open {
                drawn.push(Drawn::Tab(place.item, share));
            } else if share > 0. {
                drawn.push(Drawn::Gap(place.width * share));
            }
            place.open || share > 0.
        });
        drawn
    }
}
