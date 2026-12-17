use std::collections::VecDeque;
use std::time::Duration;

use gpui_scheduler::Instant;

use crate::{
    Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase, point, px,
};

const GLIDE_MS: f32 = 40.;
const HEAD_START_MS: f32 = 16.;
const GLIDE_SETTLED_LINES: f32 = 0.02;
const FLING_FRICTION: f32 = 4.;
const FLING_START_SPEED: f32 = 150.;
const FLING_STOP_SPEED: f32 = 12.;
const FLING_MAX_SPEED: f32 = 8000.;
const VELOCITY_WINDOW: Duration = Duration::from_millis(100);
const FINGERS_RESTED: Duration = Duration::from_millis(50);
const LONGEST_STEP: Duration = Duration::from_millis(50);

pub(crate) enum Received {
    Dispatch(ScrollEvent),
    Hold,
}

#[derive(Default)]
pub(crate) struct ScrollMotion {
    glide: Option<Glide>,
    fling: Option<Fling>,
    samples: VecDeque<(Instant, Point<f32>)>,
    pub(crate) ticking: bool,
}

struct Glide {
    remaining: Point<f32>,
    last: Instant,
    modifiers: Modifiers,
}

struct Fling {
    velocity: Point<f32>,
    last: Instant,
    modifiers: Modifiers,
}

impl ScrollMotion {
    pub(crate) fn receive(
        &mut self,
        event: ScrollEvent,
        smooth_wheel: bool,
        kinetic: bool,
        now: Instant,
    ) -> Received {
        if event.source != ScrollSource::Pointer {
            self.halt();
            return Received::Dispatch(event);
        }
        match event.delta {
            ScrollDelta::Lines(lines) => {
                self.fling = None;
                self.samples.clear();
                if !smooth_wheel || event.modifiers.control || event.modifiers.platform {
                    self.glide = None;
                    return Received::Dispatch(event);
                }
                self.wheel(event, lines, now)
            }
            ScrollDelta::Pixels(pixels) => {
                self.glide = None;
                if !kinetic {
                    self.fling = None;
                    return Received::Dispatch(event);
                }
                let still = pixels.x == px(0.) && pixels.y == px(0.);
                match event.touch_phase {
                    TouchPhase::Ended if still => {
                        self.release(event.modifiers, now);
                        Received::Hold
                    }
                    TouchPhase::Started | TouchPhase::Cancelled if still => {
                        self.halt();
                        Received::Hold
                    }
                    _ => {
                        self.fling = None;
                        self.sample(pixels, now);
                        Received::Dispatch(event)
                    }
                }
            }
        }
    }

    pub(crate) fn halt(&mut self) {
        self.glide = None;
        self.fling = None;
        self.samples.clear();
    }

    pub(crate) fn moving(&self) -> bool {
        self.glide.is_some() || self.fling.is_some()
    }

    pub(crate) fn tick(&mut self, now: Instant) -> Option<(ScrollDelta, Modifiers)> {
        if let Some(glide) = &mut self.glide {
            let elapsed = now.saturating_duration_since(glide.last).min(LONGEST_STEP);
            glide.last = now;
            let share = 1. - (-(elapsed.as_secs_f32() * 1000.) / GLIDE_MS).exp();
            let mut step = point(glide.remaining.x * share, glide.remaining.y * share);
            let left = point(glide.remaining.x - step.x, glide.remaining.y - step.y);
            let modifiers = glide.modifiers;
            if left.x.abs().max(left.y.abs()) < GLIDE_SETTLED_LINES {
                step = glide.remaining;
                self.glide = None;
            } else {
                glide.remaining = left;
            }
            return Some((ScrollDelta::Lines(step), modifiers));
        }
        let fling = self.fling.as_mut()?;
        let elapsed = now
            .saturating_duration_since(fling.last)
            .min(LONGEST_STEP)
            .as_secs_f32();
        fling.last = now;
        let decay = (-FLING_FRICTION * elapsed).exp();
        let travelled = (1. - decay) / FLING_FRICTION;
        let step = point(
            px(fling.velocity.x * travelled),
            px(fling.velocity.y * travelled),
        );
        fling.velocity = point(fling.velocity.x * decay, fling.velocity.y * decay);
        let modifiers = fling.modifiers;
        if speed(fling.velocity) < FLING_STOP_SPEED {
            self.fling = None;
        }
        Some((ScrollDelta::Pixels(step), modifiers))
    }

    fn wheel(&mut self, event: ScrollEvent, lines: Point<f32>, now: Instant) -> Received {
        if let Some(glide) = &mut self.glide {
            glide.remaining = point(
                join(glide.remaining.x, lines.x),
                join(glide.remaining.y, lines.y),
            );
            glide.modifiers = event.modifiers;
            return Received::Hold;
        }
        let share = 1. - (-HEAD_START_MS / GLIDE_MS).exp();
        let first = point(lines.x * share, lines.y * share);
        self.glide = Some(Glide {
            remaining: point(lines.x - first.x, lines.y - first.y),
            last: now,
            modifiers: event.modifiers,
        });
        Received::Dispatch(ScrollEvent {
            delta: ScrollDelta::Lines(first),
            ..event
        })
    }

    fn sample(&mut self, pixels: Point<Pixels>, now: Instant) {
        if self
            .samples
            .back()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) > FINGERS_RESTED)
        {
            self.samples.clear();
        }
        self.samples
            .push_back((now, point(f32::from(pixels.x), f32::from(pixels.y))));
        while self
            .samples
            .front()
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) > VELOCITY_WINDOW)
        {
            self.samples.pop_front();
        }
    }

    fn release(&mut self, modifiers: Modifiers, now: Instant) {
        let samples = std::mem::take(&mut self.samples);
        self.fling = None;
        let (Some((first, _)), Some((last, _))) = (samples.front(), samples.back()) else {
            return;
        };
        if samples.len() < 2 || now.saturating_duration_since(*last) > FINGERS_RESTED {
            return;
        }
        let span = last.saturating_duration_since(*first).as_secs_f32();
        if span <= 0. {
            return;
        }
        let moved = samples
            .iter()
            .skip(1)
            .fold(point(0., 0.), |sum, (_, d)| point(sum.x + d.x, sum.y + d.y));
        let mut velocity = point(moved.x / span, moved.y / span);
        let fastest = speed(velocity);
        if fastest < FLING_START_SPEED {
            return;
        }
        if fastest > FLING_MAX_SPEED {
            let scale = FLING_MAX_SPEED / fastest;
            velocity = point(velocity.x * scale, velocity.y * scale);
        }
        self.fling = Some(Fling {
            velocity,
            last: now,
            modifiers,
        });
    }
}

fn join(remaining: f32, added: f32) -> f32 {
    if remaining * added < 0. {
        added
    } else {
        remaining + added
    }
}

fn speed(velocity: Point<f32>) -> f32 {
    velocity.x.abs().max(velocity.y.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel(lines: f32) -> ScrollEvent {
        ScrollEvent {
            delta: ScrollDelta::Lines(point(0., lines)),
            ..ScrollEvent::default()
        }
    }

    fn swipe(pixels: f32, phase: TouchPhase) -> ScrollEvent {
        ScrollEvent {
            delta: ScrollDelta::Pixels(point(px(0.), px(pixels))),
            touch_phase: phase,
            ..ScrollEvent::default()
        }
    }

    fn lines(delta: ScrollDelta) -> f32 {
        match delta {
            ScrollDelta::Lines(lines) => lines.y,
            ScrollDelta::Pixels(_) => panic!("lines expected"),
        }
    }

    fn pixels(delta: ScrollDelta) -> f32 {
        match delta {
            ScrollDelta::Pixels(pixels) => f32::from(pixels.y),
            ScrollDelta::Lines(_) => panic!("pixels expected"),
        }
    }

    fn run(motion: &mut ScrollMotion, start: Instant, frames: u32) -> (Vec<ScrollDelta>, Instant) {
        let mut at = start;
        let mut steps = Vec::new();
        for _ in 0..frames {
            at += Duration::from_micros(16_667);
            match motion.tick(at) {
                Some((delta, _)) => steps.push(delta),
                None => break,
            }
        }
        (steps, at)
    }

    #[test]
    fn a_notch_moves_at_once_and_glides_the_rest_in_a_few_frames() {
        let mut motion = ScrollMotion::default();
        let start = Instant::now();
        let Received::Dispatch(first) = motion.receive(wheel(-3.), true, true, start) else {
            panic!("the first share goes out with the notch");
        };
        let first = lines(first.delta);
        assert!(first < -0.9 && first > -1.5, "{first}");
        let (steps, _) = run(&mut motion, start, 60);
        assert!(!motion.moving());
        assert!(steps.len() <= 12, "{} frames", steps.len());
        let total = first + steps.iter().map(|d| lines(*d)).sum::<f32>();
        assert!((total + 3.).abs() < 1e-4, "{total}");
        let sizes: Vec<f32> = steps.iter().map(|d| lines(*d).abs()).collect();
        assert!(sizes.windows(2).take(sizes.len() - 2).all(|w| w[0] >= w[1]));
    }

    #[test]
    fn notches_during_a_glide_add_up_and_a_reversal_drops_what_was_left() {
        let mut motion = ScrollMotion::default();
        let start = Instant::now();
        let Received::Dispatch(first) = motion.receive(wheel(-3.), true, true, start) else {
            panic!("dispatched");
        };
        assert!(matches!(motion.receive(wheel(-3.), true, true, start), Received::Hold));
        let (steps, at) = run(&mut motion, start, 60);
        let total = lines(first.delta) + steps.iter().map(|d| lines(*d)).sum::<f32>();
        assert!((total + 6.).abs() < 1e-4, "{total}");

        let Received::Dispatch(down) = motion.receive(wheel(-3.), true, true, at) else {
            panic!("dispatched");
        };
        motion.receive(wheel(3.), true, true, at);
        let (steps, _) = run(&mut motion, at, 60);
        let total = lines(down.delta) + steps.iter().map(|d| lines(*d)).sum::<f32>();
        assert!(total > 2. && total < 3., "{total}");
    }

    #[test]
    fn a_notch_with_control_held_passes_untouched() {
        let mut motion = ScrollMotion::default();
        let mut zoom = wheel(-3.);
        zoom.modifiers.control = true;
        let Received::Dispatch(event) = motion.receive(zoom, true, true, Instant::now()) else {
            panic!("dispatched");
        };
        assert_eq!(lines(event.delta), -3.);
        assert!(!motion.moving());
    }

    #[test]
    fn without_smoothing_a_notch_passes_untouched() {
        let mut motion = ScrollMotion::default();
        let Received::Dispatch(event) = motion.receive(wheel(-3.), false, true, Instant::now())
        else {
            panic!("dispatched");
        };
        assert_eq!(lines(event.delta), -3.);
        assert!(!motion.moving());
    }

    fn stroke(motion: &mut ScrollMotion, start: Instant, step: f32, events: u32) -> Instant {
        let mut at = start;
        for _ in 0..events {
            at += Duration::from_millis(8);
            let Received::Dispatch(event) =
                motion.receive(swipe(step, TouchPhase::Moved), true, true, at)
            else {
                panic!("finger motion is dispatched");
            };
            assert_eq!(pixels(event.delta), step);
        }
        at
    }

    #[test]
    fn lifting_the_fingers_at_speed_coasts_and_slows_down() {
        let mut motion = ScrollMotion::default();
        let at = stroke(&mut motion, Instant::now(), -16., 10);
        let lift = at + Duration::from_millis(4);
        assert!(matches!(
            motion.receive(swipe(0., TouchPhase::Ended), true, true, lift),
            Received::Hold
        ));
        assert!(motion.moving());
        let (steps, _) = run(&mut motion, lift, 600);
        assert!(!motion.moving());
        let travelled: f32 = steps.iter().map(|d| pixels(*d)).sum();
        assert!(travelled < -400. && travelled > -560., "{travelled}");
        let sizes: Vec<f32> = steps.iter().map(|d| pixels(*d).abs()).collect();
        assert!(sizes.windows(2).all(|w| w[0] >= w[1]));
        assert!(steps.len() > 40 && steps.len() < 120, "{} frames", steps.len());
    }

    #[test]
    fn fingers_that_rested_before_lifting_do_not_coast() {
        let mut motion = ScrollMotion::default();
        let at = stroke(&mut motion, Instant::now(), -16., 10);
        motion.receive(
            swipe(0., TouchPhase::Ended),
            true,
            true,
            at + Duration::from_millis(120),
        );
        assert!(!motion.moving());
    }

    #[test]
    fn a_slow_stroke_does_not_coast() {
        let mut motion = ScrollMotion::default();
        let at = stroke(&mut motion, Instant::now(), -0.5, 10);
        motion.receive(swipe(0., TouchPhase::Ended), true, true, at);
        assert!(!motion.moving());
    }

    #[test]
    fn touching_the_pad_or_moving_again_stops_a_fling() {
        let mut motion = ScrollMotion::default();
        let at = stroke(&mut motion, Instant::now(), -16., 10);
        motion.receive(swipe(0., TouchPhase::Ended), true, true, at);
        assert!(motion.moving());
        assert!(matches!(
            motion.receive(swipe(0., TouchPhase::Started), true, true, at),
            Received::Hold
        ));
        assert!(!motion.moving());

        let at = stroke(&mut motion, at, -16., 10);
        motion.receive(swipe(0., TouchPhase::Ended), true, true, at);
        assert!(motion.moving());
        stroke(&mut motion, at, 4., 1);
        assert!(!motion.moving());
    }

    #[test]
    fn without_kinetic_scrolling_a_lift_passes_untouched() {
        let mut motion = ScrollMotion::default();
        let mut at = Instant::now();
        for _ in 0..10 {
            at += Duration::from_millis(8);
            motion.receive(swipe(-16., TouchPhase::Moved), true, false, at);
        }
        assert!(matches!(
            motion.receive(swipe(0., TouchPhase::Ended), true, false, at),
            Received::Dispatch(_)
        ));
        assert!(!motion.moving());
    }
}
