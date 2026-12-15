//! Topic scoring off the game thread. Messages are cut to
//! [`MAX_TOPIC_CHARS`] and queued to a worker thread that owns the
//! (possibly slow) embedding scorer. When the queue is full the keyword
//! dictionary scores the message on the spot instead.

use std::sync::mpsc::{self, Receiver, SyncSender, TrySendError};
use std::thread;

use nosmon_art::Element;
use nosmon_core::topic::{KeywordScorer, TopicScorer};

/// Only this many characters of a message are scored.
pub const MAX_TOPIC_CHARS: usize = 500;
/// Messages waiting for the embedding scorer.
pub const TOPIC_QUEUE_LEN: usize = 64;

/// One message to score. `row` is the speech row to fill in.
#[derive(Debug, Clone)]
pub struct TopicJob {
    pub row: i64,
    pub room: String,
    pub author: String,
    pub text: String,
    pub at: u64,
}

pub type Scored = (TopicJob, Vec<(Element, f32)>);

pub struct TopicQueue {
    jobs: SyncSender<TopicJob>,
    done: Receiver<Scored>,
    pending: usize,
}

/// First [`MAX_TOPIC_CHARS`] characters of `text`.
pub fn clip(text: &str) -> &str {
    match text.char_indices().nth(MAX_TOPIC_CHARS) {
        Some((i, _)) => &text[..i],
        None => text,
    }
}

impl TopicQueue {
    /// Starts the worker thread with `scorer`.
    pub fn start(scorer: Box<dyn TopicScorer + Send>, capacity: usize) -> Self {
        let (jobs, rx) = mpsc::sync_channel::<TopicJob>(capacity);
        let (tx, done) = mpsc::channel();
        thread::Builder::new()
            .name("nosmon-topic".into())
            .spawn(move || {
                for job in rx {
                    let points = scorer.score(&job.text);
                    if tx.send((job, points)).is_err() {
                        break;
                    }
                }
            })
            .expect("spawn topic thread");
        TopicQueue {
            jobs,
            done,
            pending: 0,
        }
    }

    /// Queues `job`; when the queue is full, scores it with the keyword
    /// dictionary right away and returns that result.
    pub fn submit(&mut self, mut job: TopicJob) -> Option<Scored> {
        job.text = clip(&job.text).to_owned();
        match self.jobs.try_send(job) {
            Ok(()) => {
                self.pending += 1;
                None
            }
            Err(TrySendError::Full(job) | TrySendError::Disconnected(job)) => {
                let points = KeywordScorer.score(&job.text);
                Some((job, points))
            }
        }
    }

    /// Results that are ready, without waiting.
    pub fn ready(&mut self) -> Vec<Scored> {
        let out: Vec<Scored> = self.done.try_iter().collect();
        self.pending -= out.len();
        out
    }

    /// Jobs queued or being scored.
    pub fn pending(&self) -> usize {
        self.pending
    }
}
