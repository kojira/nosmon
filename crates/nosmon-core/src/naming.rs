//! Name candidates and the verifiable name draw: index = SHA256(H‖R) mod n.

use sha2::{Digest, Sha256};

use crate::clock::{Timestamp, MINUTE};
use crate::normalize::{fold, nfkc};

/// Naming window length from the first "なづけ"; extended once when empty.
pub const NAMING_WINDOW: u64 = 10 * MINUTE;
pub const NAME_MAX_CHARS: usize = 12;

const BANNED: &[&str] = &["しね", "ころす", "fuck", "shit", "ちんこ", "まんこ"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameRejection {
    Empty,
    TooLong,
    Url,
    Mention,
    Banned,
}

/// Checks a candidate; returns the NFKC-normalised name when accepted.
pub fn validate_name(raw: &str) -> Result<String, NameRejection> {
    let name = nfkc(raw).trim().to_owned();
    let folded = fold(&name);
    if name.is_empty() {
        return Err(NameRejection::Empty);
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(NameRejection::TooLong);
    }
    if folded.contains("http://") || folded.contains("https://") || folded.contains("www.") {
        return Err(NameRejection::Url);
    }
    if folded.contains("nostr:") || folded.contains("npub1") || name.starts_with('@') {
        return Err(NameRejection::Mention);
    }
    if BANNED.iter().any(|b| folded.contains(b)) {
        return Err(NameRejection::Banned);
    }
    Ok(name)
}

/// One candidate per person; later submissions overwrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub pubkey: String,
    pub name: String,
    pub created_at: Timestamp,
}

/// Collected candidates for one seeding.
#[derive(Debug, Clone, Default)]
pub struct NamingBook {
    pub opened_at: Timestamp,
    pub deadline: Timestamp,
    pub extended: bool,
    pub candidates: Vec<Candidate>,
}

/// Outcome when the naming deadline is reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeadlineOutcome {
    /// Publish the list and its hash, then wait for R.
    Draw { list: String, hash: [u8; 32] },
    /// No candidates: deadline moved by another window.
    Extended { deadline: Timestamp },
    /// Still no candidates after the extension: seeding is cancelled.
    Cancelled,
}

impl NamingBook {
    pub fn open(now: Timestamp) -> Self {
        NamingBook {
            opened_at: now,
            deadline: now + NAMING_WINDOW,
            ..Default::default()
        }
    }

    pub fn is_open(&self, now: Timestamp) -> bool {
        now < self.deadline
    }

    pub fn submit(&mut self, pubkey: &str, raw: &str, now: Timestamp) -> Result<(), NameRejection> {
        let name = validate_name(raw)?;
        self.candidates.retain(|c| c.pubkey != pubkey);
        self.candidates.push(Candidate {
            pubkey: pubkey.to_owned(),
            name,
            created_at: now,
        });
        Ok(())
    }

    /// Candidates ordered by creation time (pubkey breaks ties).
    pub fn ordered(&self) -> Vec<&Candidate> {
        let mut v: Vec<&Candidate> = self.candidates.iter().collect();
        v.sort_by(|a, b| (a.created_at, &a.pubkey).cmp(&(b.created_at, &b.pubkey)));
        v
    }

    pub fn close(&mut self) -> DeadlineOutcome {
        if self.candidates.is_empty() {
            if self.extended {
                return DeadlineOutcome::Cancelled;
            }
            self.extended = true;
            self.deadline += NAMING_WINDOW;
            return DeadlineOutcome::Extended {
                deadline: self.deadline,
            };
        }
        let list = candidate_list(&self.ordered());
        let hash = list_hash(&list);
        DeadlineOutcome::Draw { list, hash }
    }
}

/// The published list: one `pubkey\tname` line per candidate, in order.
pub fn candidate_list(ordered: &[&Candidate]) -> String {
    ordered
        .iter()
        .map(|c| format!("{}\t{}", c.pubkey, c.name))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn list_hash(list: &str) -> [u8; 32] {
    Sha256::digest(list.as_bytes()).into()
}

/// index = SHA256(H ‖ R) mod n, where R comes from [`combine_r`] and the
/// digest is read as a big-endian integer.
pub fn draw_index(h: &[u8; 32], r: &[u8; 32], n: usize) -> usize {
    assert!(n > 0, "draw needs at least one candidate");
    let mut hasher = Sha256::new();
    hasher.update(h);
    hasher.update(r);
    let digest = hasher.finalize();
    let n = n as u128;
    digest
        .iter()
        .fold(0u128, |acc, &b| (acc * 256 + b as u128) % n) as usize
}

/// R = SHA256 of the 32-byte event ids of the messages in the R window
/// (the 10 minutes after the deadline), concatenated in ascending order.
pub fn combine_r(ids: &[[u8; 32]]) -> [u8; 32] {
    let mut sorted = ids.to_vec();
    sorted.sort();
    let mut hasher = Sha256::new();
    for id in &sorted {
        hasher.update(id);
    }
    hasher.finalize().into()
}

/// Parses a 64-char hex event id into bytes.
pub fn parse_event_id(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, chunk) in hex.as_bytes().chunks(2).enumerate() {
        let s = std::str::from_utf8(chunk).ok()?;
        out[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(out)
}
