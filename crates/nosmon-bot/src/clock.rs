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

    /// Clock for a restart: game time never goes back behind the log
    /// (`last_logged`), even in fast-forward test mode.
    pub fn resuming(scale: f64, last_logged: Option<Timestamp>) -> Self {
        let start = wall_now().max(last_logged.unwrap_or(0));
        Self::starting_at(start, scale)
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

/// Events whose `created_at` differs from the receipt time by more than
/// this are not counted as speech (neither for care nor for liveliness).
pub const MAX_SKEW: u64 = 10 * 60;

/// True when `created_at` (wall seconds) is more than [`MAX_SKEW`] away
/// from now in either direction.
pub fn skewed(created_at: Timestamp) -> bool {
    wall_now().abs_diff(created_at) > MAX_SKEW
}

pub fn wall_now() -> Timestamp {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Shared clock handle; tests can swap in a manual clock.
pub type SharedClock = Arc<dyn Clock + Send + Sync>;
