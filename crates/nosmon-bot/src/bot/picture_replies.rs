//! Replies that wait for their picture. A picture that is not uploaded yet
//! is uploaded on its own thread for at most [`REPLY_PICTURE_WAIT`]; the
//! reply goes out when it is done (without the picture on failure or
//! timeout). The bot keeps handling other rooms and ticks meanwhile.
//! A monster's replies go out in the order of the commands.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

use anyhow::Result;
use nosmon_art::Action;
use nostr_sdk::prelude::{Event, Keys};
use tokio::sync::mpsc::UnboundedSender;

use super::action_picture::{with_picture, ActionPicture, PictureSource};
use super::Bot;
use crate::blossom::BlobDescriptor;
use crate::clock::wall_now;

/// Queue of the doctor's replies with dex pictures (monster ids are hex).
pub(crate) const DOCTOR_QUEUE: &str = "doctor";
/// A reply waits at most this long for its picture's upload.
pub const REPLY_PICTURE_WAIT: Duration = Duration::from_secs(15);
/// Extra wait before a reply stops waiting for an upload thread that never
/// answered.
const REPLY_PICTURE_GRACE: Duration = Duration::from_secs(5);

/// (monster id, cache key, upload result).
type Uploaded = (String, String, Result<BlobDescriptor>);

enum PictureState {
    /// Waiting for the upload of this cache key.
    Waiting {
        key: String,
        until: Instant,
    },
    Done(Option<ActionPicture>),
}

struct PendingReply {
    keys: Keys,
    room: String,
    to: Event,
    text: String,
    picture: PictureState,
}

pub struct PictureReplies {
    /// Monster id → its replies, oldest first.
    queues: HashMap<String, VecDeque<PendingReply>>,
    done_tx: Sender<Uploaded>,
    done_rx: Receiver<Uploaded>,
    /// Told when an upload thread has its result.
    waker: Option<UnboundedSender<()>>,
}

impl Default for PictureReplies {
    fn default() -> Self {
        let (done_tx, done_rx) = channel();
        PictureReplies {
            queues: HashMap::new(),
            done_tx,
            done_rx,
            waker: None,
        }
    }
}

impl Bot {
    /// Called when a reply's picture upload (or a portrait) has finished, so that
    /// [`Bot::drain`] is run soon and the reply goes out.
    pub fn set_reply_waker(&mut self, waker: UnboundedSender<()>) {
        self.set_portrait_waker(waker.clone());
        self.picture_replies.waker = Some(waker);
    }

    /// Replies still waiting for their picture.
    pub fn picture_replies_pending(&self) -> usize {
        self.picture_replies
            .queues
            .values()
            .map(VecDeque::len)
            .sum()
    }

    /// Replies as monster `id` with the picture of it doing `action`.
    pub(crate) fn reply_pictured(
        &mut self,
        keys: &Keys,
        id: &str,
        room: &str,
        event: &Event,
        text: &str,
        action: Action,
    ) -> Result<()> {
        self.reply_maybe_pictured(keys, id, room, event, text, Some(action))
    }

    /// Like [`Bot::reply_pictured`]; with no `action` the reply has no
    /// picture but still keeps its place after the monster's earlier replies.
    pub(crate) fn reply_maybe_pictured(
        &mut self,
        keys: &Keys,
        id: &str,
        room: &str,
        event: &Event,
        text: &str,
        action: Option<Action>,
    ) -> Result<()> {
        let source = match action {
            Some(a) => self.find_action_picture(id, a),
            None => PictureSource::Ready(None),
        };
        self.reply_with_source(keys, id, room, event, text, source)
    }

    /// Queues a reply under `id` (a monster id, or [`DOCTOR_QUEUE`] for
    /// the doctor's dex pictures) with the picture from `source`.
    pub(crate) fn reply_with_source(
        &mut self,
        keys: &Keys,
        id: &str,
        room: &str,
        event: &Event,
        text: &str,
        source: PictureSource,
    ) -> Result<()> {
        let picture = match source {
            PictureSource::Ready(p) => PictureState::Done(p),
            PictureSource::Upload { key, png } => {
                self.start_reply_upload(id, &key, png);
                let until = Instant::now() + REPLY_PICTURE_WAIT + REPLY_PICTURE_GRACE;
                PictureState::Waiting { key, until }
            }
        };
        self.picture_replies
            .queues
            .entry(id.to_owned())
            .or_default()
            .push_back(PendingReply {
                keys: keys.clone(),
                room: room.to_owned(),
                to: event.clone(),
                text: text.to_owned(),
                picture,
            });
        self.publish_picture_replies(false)
    }

    /// Uploads `png` on its own thread unless the same key is on its way.
    fn start_reply_upload(&mut self, id: &str, key: &str, png: Vec<u8>) {
        let on_its_way = self.picture_replies.queues.get(id).is_some_and(|q| {
            q.iter()
                .any(|r| matches!(&r.picture, PictureState::Waiting { key: k, .. } if k == key))
        });
        if on_its_way {
            return;
        }
        let keys = if id == DOCTOR_QUEUE {
            self.doctor.clone()
        } else {
            self.monster_keys(id)
        };
        let blossom = self.blossom.clone();
        let (tx, waker) = (
            self.picture_replies.done_tx.clone(),
            self.picture_replies.waker.clone(),
        );
        let (id, key) = (id.to_owned(), key.to_owned());
        std::thread::spawn(move || {
            let uploaded =
                blossom.upload_png_within(&keys, &png, wall_now(), Some(REPLY_PICTURE_WAIT));
            let _ = tx.send((id, key, uploaded));
            if let Some(wake) = waker {
                let _ = wake.send(());
            }
        });
    }

    /// Takes finished uploads and publishes every reply whose picture is
    /// settled, in order per monster. With `all`, waiting replies go out
    /// without their picture (on stop).
    pub(crate) fn publish_picture_replies(&mut self, all: bool) -> Result<()> {
        while let Ok((id, key, uploaded)) = self.picture_replies.done_rx.try_recv() {
            let picture = if id == DOCTOR_QUEUE {
                self.uploaded_dex_picture(key.clone(), uploaded)
            } else {
                self.uploaded_action_picture(&id, key.clone(), uploaded)
            };
            for r in self
                .picture_replies
                .queues
                .get_mut(&id)
                .into_iter()
                .flatten()
            {
                if matches!(&r.picture, PictureState::Waiting { key: k, .. } if *k == key) {
                    r.picture = PictureState::Done(picture.clone());
                }
            }
        }
        let now = Instant::now();
        let mut ready = Vec::new();
        for (id, queue) in self.picture_replies.queues.iter_mut() {
            while let Some(r) = queue.front() {
                if let PictureState::Waiting { until, .. } = r.picture {
                    if !all && now < until {
                        break;
                    }
                    tracing::warn!(monster = %id, "reply sent without its picture (upload still running)");
                }
                ready.extend(queue.pop_front());
            }
        }
        self.picture_replies.queues.retain(|_, q| !q.is_empty());
        for r in ready {
            let picture = match r.picture {
                PictureState::Done(p) => p,
                PictureState::Waiting { .. } => None,
            };
            let (text, tags) = with_picture(&r.text, picture);
            self.reply_tagged(&r.keys, &r.room, &r.to, &text, tags)?;
        }
        Ok(())
    }
}
