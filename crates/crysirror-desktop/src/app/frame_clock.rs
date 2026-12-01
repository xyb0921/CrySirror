// SPDX-License-Identifier: MPL-2.0
use std::time::{Duration, Instant};

const SIMULATION_STEP_LIMIT: Duration = Duration::from_millis(250);

pub(super) struct FrameClock {
    last_sample: Instant,
    simulation_remainder: Duration,
    active_time: Duration,
}

impl FrameClock {
    pub(super) fn new(now: Instant, logical_ms: u64) -> Self {
        Self {
            last_sample: now,
            simulation_remainder: Duration::ZERO,
            active_time: Duration::from_millis(logical_ms),
        }
    }

    pub(super) fn finish_active_interval(&mut self, now: Instant) {
        self.active_time = self
            .active_time
            .saturating_add(now.saturating_duration_since(self.last_sample));
        self.reanchor(now);
    }

    pub(super) fn reanchor(&mut self, now: Instant) {
        self.last_sample = now;
        self.simulation_remainder = Duration::ZERO;
    }

    pub(super) fn sample(&mut self, now: Instant, fixed: bool) -> (u64, Option<u64>) {
        let elapsed = now.saturating_duration_since(self.last_sample);
        self.last_sample = now;
        if fixed {
            self.simulation_remainder = Duration::ZERO;
            return (16, None);
        }

        let simulated = elapsed.min(SIMULATION_STEP_LIMIT) + self.simulation_remainder;
        let step_ms = simulated.as_millis() as u64;
        self.simulation_remainder = simulated - Duration::from_millis(step_ms);
        self.active_time = self.active_time.saturating_add(elapsed);
        (
            step_ms,
            Some(u64::try_from(self.active_time.as_millis()).unwrap_or(u64::MAX)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_presentation_consumes_the_full_active_interval_and_fraction() {
        let start = Instant::now();
        let mut clock = FrameClock::new(start, 1000);
        let sample = start + Duration::from_micros(16_500);
        assert_eq!(clock.sample(sample, false), (16, Some(1016)));
        let resume = sample + Duration::from_micros(825_750);
        assert_eq!(clock.sample(resume, false), (250, Some(1842)));
        assert_eq!(
            clock.sample(resume + Duration::from_micros(500), false),
            (1, Some(1842))
        );
    }

    #[test]
    fn an_uninterrupted_host_keeps_elapsed_time_beyond_one_minute() {
        let start = Instant::now();
        let mut clock = FrameClock::new(start, 900);
        let wake = start + Duration::from_secs(65);
        assert_eq!(clock.sample(wake, false), (250, Some(65_900)));
        assert_eq!(
            clock.sample(wake + Duration::from_millis(17), false),
            (17, Some(65_917))
        );
    }

    #[test]
    fn reanchor_excludes_the_pause_and_fixed_frames_use_logical_time() {
        let start = Instant::now();
        let mut clock = FrameClock::new(start, 100);
        assert_eq!(
            clock.sample(start + Duration::from_millis(20), false),
            (20, Some(120))
        );
        // Resizing an active window closes the current simulation sample but
        // retains the time before the pause for the next visual publication.
        clock.finish_active_interval(start + Duration::from_millis(28));
        let resume = start + Duration::from_secs(3600);
        clock.reanchor(resume);
        assert_eq!(
            clock.sample(resume + Duration::from_millis(16), false),
            (16, Some(144))
        );
        let mut fixed = FrameClock::new(start, 100);
        assert_eq!(fixed.sample(resume, true), (16, None));
    }
}
