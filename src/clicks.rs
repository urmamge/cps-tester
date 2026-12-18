//! Counts the clicks for timed runs and drags.

use std::time::{Duration, Instant};

pub const LENGTHS: [f32; 6] = [0.5, 1.0, 3.0, 5.0, 10.0, 15.0];

/// Clicks closer together than this belong to the same drag (same as Drag Trainer).
const DRAG_GAP: Duration = Duration::from_millis(100);

// A drag usually carries on past the end of a run, and without this it would start a new one
// and wipe the result.
const RESTART_AFTER: Duration = Duration::from_millis(700);
const RESTART_QUIET: Duration = Duration::from_millis(300);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Idle,
    Running { start: Instant },
    Done { end: Instant, last_press: Instant },
}

pub struct Timed {
    pub secs: f32,
    pub clicks: u32,
    pub state: State,
}

impl Timed {
    pub fn new(secs: f32) -> Self {
        Self { secs, clicks: 0, state: State::Idle }
    }

    /// Ends the run if its time is up.
    pub fn tick(&mut self, now: Instant) {
        if let State::Running { start } = self.state {
            let end = start + Duration::from_secs_f32(self.secs);
            if now >= end {
                self.state = State::Done { end, last_press: end };
            }
        }
    }

    pub fn click(&mut self, now: Instant) {
        self.tick(now);
        match self.state {
            State::Running { .. } => self.clicks += 1,
            State::Done { .. } if !self.can_restart(now) => {
                if let State::Done { last_press, .. } = &mut self.state {
                    *last_press = now;
                }
            }
            State::Idle | State::Done { .. } => {
                self.clicks = 1;
                self.state = State::Running { start: now };
            }
        }
    }

    pub fn can_restart(&self, now: Instant) -> bool {
        self.restart_at().is_some_and(|t| now >= t)
    }

    /// When the next click will start a new run (finished runs only).
    pub fn restart_at(&self) -> Option<Instant> {
        match self.state {
            State::Done { end, last_press } => Some((end + RESTART_AFTER).max(last_press + RESTART_QUIET)),
            _ => None,
        }
    }

    pub fn cps(&self) -> f32 {
        self.clicks as f32 / self.secs
    }
}

#[derive(Default)]
pub struct Drags {
    pub counts: Vec<u32>,
    last: Option<Instant>,
}

impl Drags {
    pub fn click(&mut self, now: Instant) {
        match (self.last, self.counts.last_mut()) {
            (Some(last), Some(n)) if now.duration_since(last) <= DRAG_GAP => *n += 1,
            _ => self.counts.push(1),
        }
        self.last = Some(now);
    }

    pub fn best(&self) -> u32 {
        self.counts.iter().copied().max().unwrap_or(0)
    }

    pub fn average(&self) -> f32 {
        self.counts.iter().sum::<u32>() as f32 / self.counts.len().max(1) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn counts_only_clicks_inside_the_time() {
        let t = Instant::now();
        let mut run = Timed::new(0.5);
        for i in 0..20 {
            run.click(t + ms(i * 50)); // 0..950 ms, ten of them before 500
        }
        assert_eq!(run.clicks, 10);
        assert_eq!(run.cps(), 20.0);
    }

    #[test]
    fn carrying_on_past_the_end_doesnt_restart() {
        let t = Instant::now();
        let mut run = Timed::new(1.0);
        for i in 0..300 {
            run.click(t + ms(i * 10)); // still going two seconds after the end
        }
        assert_eq!(run.clicks, 100);
        assert!(!run.can_restart(t + ms(3000)));
        run.click(t + ms(3400));
        assert_eq!(run.clicks, 1);
        assert_eq!(run.state, State::Running { start: t + ms(3400) });
    }

    #[test]
    fn gap_splits_drags() {
        let t = Instant::now();
        let mut d = Drags::default();
        for at in [0, 10, 20, 120, 221, 230] {
            d.click(t + ms(at));
        }
        assert_eq!(d.counts, [4, 2]);
        assert_eq!(d.best(), 4);
        assert_eq!(d.average(), 3.0);
    }
}
