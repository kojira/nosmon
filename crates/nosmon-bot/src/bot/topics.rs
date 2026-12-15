//! Topic points: messages go to the scoring queue; results are applied to
//! the monsters in the room when they come back.

use anyhow::Result;
use nosmon_core::topic::skip_topic;
use nosmon_core::types::{element_key, TypeScores};

use super::Bot;
use crate::entry::Entry;
use crate::topic_queue::{Scored, TopicJob};

impl Bot {
    /// Queues a message for scoring when a monster is in `room` and the
    /// author still has topic points left this hour. The text is only
    /// held until it is scored and is never stored.
    pub(crate) fn queue_topic(
        &mut self,
        row: i64,
        room: &str,
        author: &str,
        text: &str,
        at: u64,
    ) -> Result<()> {
        if self.world.in_room(room).is_empty()
            || skip_topic(text)
            || self.topic_limiter.remaining(author, at) <= 0.0
        {
            return Ok(());
        }
        let job = TopicJob {
            row,
            room: room.to_owned(),
            author: author.to_owned(),
            text: text.to_owned(),
            at,
        };
        if let Some(done) = self.topics.submit(job) {
            self.apply_topic(done)?;
        }
        Ok(())
    }

    /// Applies every finished score. Called on each event and tick.
    pub fn drain_topics(&mut self) -> Result<()> {
        for done in self.topics.ready() {
            self.apply_topic(done)?;
        }
        Ok(())
    }

    /// Messages still waiting for the scorer.
    pub fn topics_pending(&self) -> usize {
        self.topics.pending()
    }

    fn apply_topic(&mut self, (job, points): Scored) -> Result<()> {
        let mut gained = TypeScores::default();
        self.topic_limiter
            .take(&job.author, &points, job.at, &mut gained);
        let ids: Vec<String> = self
            .world
            .in_room(&job.room)
            .iter()
            .map(|e| e.monster.id.clone())
            .collect();
        let mut pairs = Vec::new();
        for &e in nosmon_art::Element::ALL {
            let pts = gained.get(e);
            if pts <= 0.0 {
                continue;
            }
            pairs.push((element_key(e), pts));
            for id in &ids {
                self.record(Entry::Topic {
                    monster: id.clone(),
                    element: element_key(e).to_owned(),
                    points: pts,
                })?;
            }
        }
        if !pairs.is_empty() {
            self.db
                .set_speech_points(job.row, &serde_json::to_string(&pairs)?)?;
        }
        Ok(())
    }
}
