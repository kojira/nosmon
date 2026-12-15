//! Game clock: real time scaled by `time_scale` for fast-forward tests.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use nosmon_core::clock::{Clock, Timestamp};

/// Game time = start + (real elapsed) × scale. With scale 1 it is wall time.
#[derive(Debug)]
pub struct ScaledClock {
    start_game: Timestamp,
    /// Extra seconds added by [`ScaledClock::advance`] (test time jumps).
    offset: AtomicU64,
    start_real: Instant,
    scale: f64,
}

impl ScaledClock {
    pub fn new(scale: f64) -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self::starting_at(now, scale)
    }

    pub fn starting_at(start_game: Timestamp, scale: f64) -> Self {
        ScaledClock {
            start_game,
            offset: AtomicU64::new(0),
            start_real: Instant::now(),
            scale,
        }
    }

    /// Jumps the game clock forward (fast-forward tests).
    pub fn advance(&self, secs: u64) {
        self.offset.fetch_add(secs, Ordering::SeqCst);
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// Converts an event `created_at` (wall time) to game time. The delivery
    /// delay is kept in real seconds so the 10-minute lateness rule means
    /// real lateness even when the game runs fast.
    pub fn game_time_of(&self, wall: Timestamp) -> Timestamp {
        self.now().saturating_sub(wall_now().saturating_sub(wall))
    }
}

impl Clock for ScaledClock {
    fn now(&self) -> Timestamp {
        let real = self.start_real.elapsed().as_secs_f64();
        self.start_game + (real * self.scale) as u64 + self.offset.load(Ordering::SeqCst)
    }
}

pub fn wall_now() -> Timestamp {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Shared clock handle; tests can swap in a manual clock.
pub type SharedClock = Arc<dyn Clock + Send + Sync>;
