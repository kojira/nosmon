//! Per-person limits measured in wall time.

use std::collections::{HashMap, VecDeque};

const WINDOW: u64 = 60;

/// At most `max` commands per person per minute; excess is dropped silently.
#[derive(Debug, Default)]
pub struct CommandLimiter {
    max: usize,
    hits: HashMap<String, VecDeque<u64>>,
}

impl CommandLimiter {
    pub fn new(max: u32) -> Self {
        CommandLimiter {
            max: max as usize,
            hits: HashMap::new(),
        }
    }

    /// Records a command at `now` and says whether it may be handled.
    pub fn allow(&mut self, who: &str, now: u64) -> bool {
        let q = self.hits.entry(who.to_owned()).or_default();
        while q.front().is_some_and(|&t| t + WINDOW <= now) {
            q.pop_front();
        }
        if q.len() >= self.max {
            return false;
        }
        q.push_back(now);
        true
    }

    /// Forgets people with no command in the last minute.
    pub fn purge(&mut self, now: u64) {
        self.hits
            .retain(|_, q| q.back().is_some_and(|&t| t + WINDOW > now));
    }

    pub fn tracked(&self) -> usize {
        self.hits.len()
    }
}

/// "Unknown command" help goes to the same person at most once a minute.
#[derive(Debug, Default)]
pub struct OncePerMinute {
    last: HashMap<String, u64>,
}

impl OncePerMinute {
    pub fn allow(&mut self, who: &str, now: u64) -> bool {
        match self.last.get(who) {
            Some(&t) if now < t + WINDOW => false,
            _ => {
                self.last.insert(who.to_owned(), now);
                true
            }
        }
    }

    /// Forgets people whose minute has passed.
    pub fn purge(&mut self, now: u64) {
        self.last.retain(|_, t| *t + WINDOW > now);
    }

    pub fn tracked(&self) -> usize {
        self.last.len()
    }
}
