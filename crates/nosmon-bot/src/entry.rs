//! Entries of the append-only change log. Replaying them rebuilds the world.

use serde::{Deserialize, Serialize};

use crate::snapshot::MonsterSnap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Entry {
    /// "たねまき" accepted; naming opens.
    Seeded {
        room: String,
        by: String,
        at: u64,
        deadline: u64,
    },
    /// The doctor asked for a zap to `ask` (its reply) before seeding `room`.
    SeedAsked {
        room: String,
        ask: String,
        by: String,
        at: u64,
    },
    /// A verified zap to `ask` paid for seeding; the ask is used up.
    SeedZapped {
        ask: String,
        sender: String,
        msat: u64,
        receipt: String,
    },
    NameSubmitted {
        room: String,
        pubkey: String,
        name: String,
        at: u64,
    },
    NamingExtended {
        room: String,
        deadline: u64,
    },
    NamingCancelled {
        room: String,
    },
    /// "しめきり": naming closed early at `at` (the deadline moves there).
    NamingClosed {
        room: String,
        at: u64,
    },
    /// Candidate list and its hash H were published; waiting for R.
    DrawPublished {
        room: String,
        list: String,
        hash: String,
    },
    /// Name drawn with R; the egg exists from now on.
    Born {
        room: String,
        r: String,
        index: usize,
        snap: MonsterSnap,
    },
    /// Full monster state after a change (care, tick events, hourly).
    State {
        cause: String,
        snap: MonsterSnap,
    },
    /// One care, for rankings and evolution audits.
    Care {
        monster: String,
        room: String,
        pubkey: String,
        command: String,
        at: u64,
        before: [u8; 6],
        after: [u8; 6],
        /// Food group of a feed ("fish", "plain", "unknown"); none in older logs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        food: Option<String>,
        /// Play key of a play ("mud"); none in older logs.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        play: Option<String>,
    },
    /// Topic points from a chat message (the text itself is not kept).
    Topic {
        monster: String,
        element: String,
        points: f32,
    },
    /// The room creator said "とめて".
    Stopped {
        room: String,
        by: String,
    },
    /// Uploaded picture for a monster.
    Picture {
        monster: String,
        sha256: String,
        url: String,
    },
    /// Uploaded picture of a monster eating, playing or bathing. `key` is the look
    /// key plus the action ("…|play:mud"); the same key reuses `url`.
    ActionPicture {
        monster: String,
        key: String,
        sha256: String,
        url: String,
    },
    /// Uploaded dex picture (a page or one species), signed by the doctor.
    /// `key` names the view and its contents; the same key reuses `url`.
    DexPicture {
        key: String,
        sha256: String,
        url: String,
    },
    /// A species was seen for the first time (図鑑). `monster` (the first one
    /// to become it) and `room` (its home) are missing in older logs; replay
    /// fills them from the state that follows.
    Dex {
        species: String,
        at: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        monster: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        room: Option<String>,
    },
    /// A monster became `species` (every time, not only the first). `room`
    /// is its home; `carers` are everyone who had cared for it by then.
    /// Older logs have none; replay infers them from state snapshots.
    SpeciesReached {
        monster: String,
        room: String,
        species: String,
        at: u64,
        #[serde(default)]
        carers: Vec<String>,
    },
    /// A message id that goes into R (sent in the 10 minutes after the
    /// naming deadline).
    DrawMessage {
        room: String,
        id: String,
        at: u64,
    },
    /// A generated portrait of `monster` at `stage` ("larva", "adult",
    /// "elder"), made from its look `look`; the PNG is also kept as
    /// `<data_dir>/portraits/<sha256>.png`.
    Portrait {
        monster: String,
        stage: String,
        look: String,
        sha256: String,
        url: String,
    },
    /// Making the portrait of `monster` at `stage` with look `look` failed
    /// too often; it is not tried again.
    PortraitGaveUp {
        monster: String,
        stage: String,
        look: String,
    },
    /// `monster` reached `stage`; the news `text` waits for that stage's
    /// portrait and is posted with it (or alone when it is given up).
    DebutWaiting {
        monster: String,
        stage: String,
        text: String,
    },
    /// The waiting news of `monster` at `stage` was posted.
    DebutShown {
        monster: String,
        stage: String,
    },
    /// The bot stopped normally (SIGTERM / Ctrl-C) at game time `at`.
    Shutdown {
        at: u64,
    },
    /// The bot started again at `at`; the time since `stopped_at` is not
    /// counted by any timer.
    Resumed {
        at: u64,
        stopped_at: u64,
    },
}
