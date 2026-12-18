//! Which portrait to make next. One is made at a time; a failed one waits
//! [`PORTRAIT_RETRY_AFTER`] before its next try and is given up after
//! [`PORTRAIT_TRIES`] failures. Portraits of a new stage go before the
//! backfill of monsters that had none.

use std::collections::{HashMap, VecDeque};

/// Wall seconds between tries of the same portrait.
pub const PORTRAIT_RETRY_AFTER: u64 = 30 * 60;
/// Failures of the same portrait before it is given up.
pub const PORTRAIT_TRIES: u32 = 3;

/// One portrait to make: monster id and stage name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PortraitJob {
    pub monster: String,
    pub stage: String,
    /// Look key of the drawing.
    pub look: String,
    /// Posted in the room when done (a new stage); a backfill is not.
    pub announce: bool,
}

impl PortraitJob {
    fn same(&self, other: &PortraitJob) -> bool {
        self.monster == other.monster && self.stage == other.stage
    }
}

/// What happens after a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AfterFailure {
    /// Tried again from this wall time.
    RetryAt(u64),
    GiveUp,
}

#[derive(Debug, Default)]
pub struct PortraitQueue {
    waiting: VecDeque<PortraitJob>,
    running: Option<PortraitJob>,
    /// (monster, stage) → (failures, no try before this wall time).
    failures: HashMap<(String, String), (u32, u64)>,
}

impl PortraitQueue {
    /// Adds `job` unless the same portrait waits or runs. A job that
    /// announces goes first and makes a waiting copy announce too.
    pub fn want(&mut self, job: PortraitJob) {
        if self.running.as_ref().is_some_and(|r| r.same(&job)) {
            return;
        }
        if let Some(i) = self.waiting.iter().position(|w| w.same(&job)) {
            if !job.announce {
                return;
            }
            self.waiting.remove(i);
        }
        if job.announce {
            self.waiting.push_front(job);
        } else {
            self.waiting.push_back(job);
        }
    }

    /// True when this portrait waits or runs.
    pub fn has(&self, monster: &str, stage: &str) -> bool {
        let is = |j: &PortraitJob| j.monster == monster && j.stage == stage;
        self.running.as_ref().is_some_and(is) || self.waiting.iter().any(is)
    }

    /// The next job to run at wall time `now`, if none runs; it is now
    /// running until [`PortraitQueue::done`] or [`PortraitQueue::failed`].
    pub fn start(&mut self, now: u64) -> Option<PortraitJob> {
        if self.running.is_some() {
            return None;
        }
        let ready = |j: &PortraitJob| {
            let k = (j.monster.clone(), j.stage.clone());
            self.failures.get(&k).is_none_or(|&(_, t)| now >= t)
        };
        let i = self.waiting.iter().position(ready)?;
        let job = self.waiting.remove(i)?;
        self.running = Some(job.clone());
        Some(job)
    }

    pub fn running(&self) -> Option<&PortraitJob> {
        self.running.as_ref()
    }

    /// The running job finished.
    pub fn done(&mut self) -> Option<PortraitJob> {
        let job = self.running.take()?;
        self.failures
            .remove(&(job.monster.clone(), job.stage.clone()));
        Some(job)
    }

    /// The running job failed at wall time `now`: it waits again, or is
    /// given up.
    pub fn failed(&mut self, now: u64) -> Option<(PortraitJob, AfterFailure)> {
        let job = self.running.take()?;
        let key = (job.monster.clone(), job.stage.clone());
        let tries = self.failures.get(&key).map_or(0, |f| f.0) + 1;
        if tries >= PORTRAIT_TRIES {
            self.failures.remove(&key);
            return Some((job, AfterFailure::GiveUp));
        }
        let at = now + PORTRAIT_RETRY_AFTER;
        self.failures.insert(key, (tries, at));
        self.waiting.push_back(job.clone());
        Some((job, AfterFailure::RetryAt(at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(m: &str, announce: bool) -> PortraitJob {
        PortraitJob {
            monster: m.into(),
            stage: "adult".into(),
            look: "l".into(),
            announce,
        }
    }

    #[test]
    fn only_one_portrait_is_made_at_a_time() {
        let mut q = PortraitQueue::default();
        q.want(job("a", false));
        q.want(job("b", false));
        q.want(job("a", false));
        assert_eq!(q.start(0).unwrap().monster, "a");
        assert_eq!(q.start(0), None, "a still runs");
        q.want(job("a", true));
        assert_eq!(q.done().unwrap().monster, "a");
        assert_eq!(q.start(0).unwrap().monster, "b");
        q.done();
        assert_eq!(q.start(0), None);
    }

    #[test]
    fn a_new_stage_goes_before_the_backfill() {
        let mut q = PortraitQueue::default();
        q.want(job("a", false));
        q.want(job("b", false));
        q.want(job("b", true));
        let first = q.start(0).unwrap();
        assert_eq!((first.monster.as_str(), first.announce), ("b", true));
    }

    #[test]
    fn a_failed_portrait_waits_thirty_minutes_and_is_given_up_after_three() {
        let mut q = PortraitQueue::default();
        q.want(job("a", true));
        q.start(100).unwrap();
        assert_eq!(q.failed(100).unwrap().1, AfterFailure::RetryAt(1900));
        assert!(q.has("a", "adult"));
        assert_eq!(q.start(1899), None);
        q.start(1900).unwrap();
        assert_eq!(q.failed(1900).unwrap().1, AfterFailure::RetryAt(3700));
        q.start(3700).unwrap();
        assert_eq!(q.failed(3700).unwrap().1, AfterFailure::GiveUp);
        assert!(!q.has("a", "adult"));
        assert_eq!(q.start(99_999), None);
    }
}
