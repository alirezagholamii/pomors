use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Running,
    Paused,
    Complete,
}

#[derive(Debug)]
pub struct Timer {
    duration: Duration,
    elapsed_before_run: Duration,
    started_at: Duration,
    state: TimerState,
}

impl Timer {
    pub fn new(duration: Duration, now: Duration) -> Self {
        Self {
            duration,
            elapsed_before_run: Duration::ZERO,
            started_at: now,
            state: if duration.is_zero() {
                TimerState::Complete
            } else {
                TimerState::Running
            },
        }
    }

    pub fn state(&self) -> TimerState {
        self.state
    }

    pub fn elapsed(&self, now: Duration) -> Duration {
        let elapsed = match self.state {
            TimerState::Running => self.elapsed_before_run + now.saturating_sub(self.started_at),
            TimerState::Paused | TimerState::Complete => self.elapsed_before_run,
        };
        elapsed.min(self.duration)
    }

    pub fn remaining(&self, now: Duration) -> Duration {
        self.duration.saturating_sub(self.elapsed(now))
    }

    pub fn progress(&self, now: Duration) -> f64 {
        if self.duration.is_zero() {
            1.0
        } else {
            self.elapsed(now).as_secs_f64() / self.duration.as_secs_f64()
        }
    }

    pub fn pause(&mut self, now: Duration) {
        if self.state == TimerState::Running {
            self.elapsed_before_run = self.elapsed(now);
            self.state = if self.elapsed_before_run == self.duration {
                TimerState::Complete
            } else {
                TimerState::Paused
            };
        }
    }

    pub fn resume(&mut self, now: Duration) {
        if self.state == TimerState::Paused {
            self.started_at = now;
            self.state = TimerState::Running;
        }
    }

    pub fn tick(&mut self, now: Duration) {
        if self.state == TimerState::Running && self.elapsed(now) == self.duration {
            self.elapsed_before_run = self.duration;
            self.state = TimerState::Complete;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_and_resume_exclude_paused_time() {
        let mut timer = Timer::new(Duration::from_secs(60), Duration::ZERO);
        timer.pause(Duration::from_secs(20));
        assert_eq!(
            timer.remaining(Duration::from_secs(50)),
            Duration::from_secs(40)
        );
        timer.resume(Duration::from_secs(50));
        timer.tick(Duration::from_secs(89));
        assert_eq!(timer.state(), TimerState::Running);
        timer.tick(Duration::from_secs(90));
        assert_eq!(timer.state(), TimerState::Complete);
        assert_eq!(timer.remaining(Duration::from_secs(200)), Duration::ZERO);
    }

    #[test]
    fn redundant_transitions_do_not_change_time() {
        let mut timer = Timer::new(Duration::from_secs(30), Duration::ZERO);
        timer.resume(Duration::from_secs(5));
        timer.pause(Duration::from_secs(10));
        timer.pause(Duration::from_secs(20));
        timer.resume(Duration::from_secs(30));
        assert_eq!(
            timer.remaining(Duration::from_secs(35)),
            Duration::from_secs(15)
        );
    }

    #[test]
    fn zero_length_timer_is_complete() {
        let timer = Timer::new(Duration::ZERO, Duration::ZERO);
        assert_eq!(timer.state(), TimerState::Complete);
        assert_eq!(timer.progress(Duration::ZERO), 1.0);
    }
}
