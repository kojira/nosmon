//! Time is always passed in from outside; the rules never read the system clock.

/// Unix time in seconds.
pub type Timestamp = u64;

pub const MINUTE: u64 = 60;
pub const HOUR: u64 = 60 * MINUTE;
pub const DAY: u64 = 24 * HOUR;

/// Offset used for "morning", "night" and the daily type review (JST).
pub const LOCAL_OFFSET_SECS: u64 = 9 * HOUR;

/// Hour of day (0..=23) in local time.
pub fn local_hour(at: Timestamp) -> u64 {
    ((at + LOCAL_OFFSET_SECS) % DAY) / HOUR
}

/// Local day number; changes at local midnight.
pub fn local_day(at: Timestamp) -> u64 {
    (at + LOCAL_OFFSET_SECS) / DAY
}

/// Source of "now" for callers that drive the rules.
pub trait Clock {
    fn now(&self) -> Timestamp;
}

/// Manually advanced clock for tests and fast-forward runs.
#[derive(Debug, Clone, Copy, Default)]
pub struct FakeClock {
    pub now: Timestamp,
}

impl FakeClock {
    pub fn new(now: Timestamp) -> Self {
        FakeClock { now }
    }

    pub fn advance(&mut self, secs: u64) -> Timestamp {
        self.now += secs;
        self.now
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Timestamp {
        self.now
    }
}
