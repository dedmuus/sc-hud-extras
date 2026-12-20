//! Rates of change, for "time left at the current rate" values: oxygen, hydrogen fuel, and
//! quantum fuel per distance travelled.

use std::collections::VecDeque;

/// Samples of a value against a clock (time in seconds, or distance in metres), kept for a
/// sliding window. The rate is the slope between the oldest and newest sample.
#[derive(Debug, Clone)]
pub struct RateTracker {
    window: f64,
    samples: VecDeque<(f64, f64)>,
}

impl RateTracker {
    /// `window` is in the clock's unit.
    #[must_use]
    pub fn new(window: f64) -> Self {
        Self {
            window,
            samples: VecDeque::new(),
        }
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    /// Adds a sample. A clock that goes backwards starts over.
    pub fn push(&mut self, clock: f64, value: f64) {
        if !clock.is_finite() || !value.is_finite() {
            return;
        }
        if self.samples.back().is_some_and(|(c, _)| clock < *c) {
            self.samples.clear();
        }
        // A refill (value going up) starts over too: the old rate no longer applies.
        if self.samples.back().is_some_and(|(_, v)| value > *v + 1e-6) {
            self.samples.clear();
        }
        self.samples.push_back((clock, value));
        while self
            .samples
            .front()
            .is_some_and(|(c, _)| clock - c > self.window)
        {
            self.samples.pop_front();
        }
    }

    /// Change of the value per clock unit. `None` until the samples span a quarter of the window.
    #[must_use]
    pub fn rate(&self) -> Option<f64> {
        let (c0, v0) = *self.samples.front()?;
        let (c1, v1) = *self.samples.back()?;
        let span = c1 - c0;
        (span >= self.window / 4.0 && span > 0.0).then(|| (v1 - v0) / span)
    }

    /// Clock units until the value reaches zero at the current rate, if it is falling.
    #[must_use]
    pub fn until_empty(&self) -> Option<f64> {
        let rate = self.rate()?;
        let (_, value) = *self.samples.back()?;
        (rate < 0.0).then(|| (value / -rate).max(0.0))
    }

    /// The latest value.
    #[must_use]
    pub fn last(&self) -> Option<f64> {
        self.samples.back().map(|(_, v)| *v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_until_empty_at_a_steady_rate() {
        let mut r = RateTracker::new(30.0);
        assert_eq!(r.rate(), None);
        for s in 0..=20 {
            r.push(f64::from(s), 0.5 - 0.01 * f64::from(s));
        }
        assert!((r.rate().unwrap() + 0.01).abs() < 1e-9);
        assert!((r.until_empty().unwrap() - 30.0).abs() < 1e-6);
    }

    #[test]
    fn a_refill_or_a_rising_value_has_no_time_left() {
        let mut r = RateTracker::new(10.0);
        for s in 0..10 {
            r.push(f64::from(s), 0.2 + 0.01 * f64::from(s));
        }
        assert_eq!(r.until_empty(), None);
        r.push(10.0, 0.1);
        r.push(11.0, 0.9);
        assert_eq!(r.rate(), None);
    }

    #[test]
    fn old_samples_leave_the_window() {
        let mut r = RateTracker::new(10.0);
        for s in 0..10 {
            r.push(f64::from(s), 1.0 - 0.05 * f64::from(s));
        }
        for s in 10..40 {
            r.push(f64::from(s), 0.55);
        }
        assert!(r.rate().unwrap().abs() < 1e-9);
    }
}
