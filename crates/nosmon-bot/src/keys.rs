//! Per-monster keys: HKDF-SHA256(master, info = "nosmon/" + monster_id).

use hkdf::Hkdf;
use nostr_sdk::prelude::{Keys, SecretKey};
use sha2::Sha256;

/// Derives the secp256k1 keys of a monster. Deterministic for the same
/// master seed and id. In the (negligible) case that the output is not a
/// valid scalar, a counter byte is appended to `info` and it retries.
pub fn monster_keys(master: &[u8; 32], monster_id: &str) -> Keys {
    let hk = Hkdf::<Sha256>::new(None, master);
    let base = format!("nosmon/{monster_id}");
    let mut info = base.clone().into_bytes();
    for counter in 0u8..=255 {
        let mut okm = [0u8; 32];
        hk.expand(&info, &mut okm)
            .expect("32 bytes is a valid length");
        if let Ok(sk) = SecretKey::from_slice(&okm) {
            return Keys::new(sk);
        }
        info = base.clone().into_bytes();
        info.push(counter);
    }
    unreachable!("HKDF produced 256 invalid scalars in a row")
}
