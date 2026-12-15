//! Which room relay hints the bot may connect to. Hints are written by any
//! poster, so only public `wss://` relays by host name are accepted.

use nostr_sdk::prelude::{Host, RelayUrl, Url};

/// Host name suffixes that never name a public relay.
const PRIVATE_SUFFIXES: &[&str] = &[".localhost", ".local", ".internal"];

/// The normalized URL when `hint` is a `wss://` relay on a public host
/// name: no IP literal, not localhost, `.local` or `.internal`, and at
/// least one dot.
pub fn public_relay_hint(hint: &str) -> Option<String> {
    let url = Url::parse(hint).ok()?;
    if url.scheme() != "wss" || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    // IP literals (in any form, after normalization) are not domains.
    let Host::Domain(host) = url.host()? else {
        return None;
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let private = host == "localhost"
        || !host.contains('.')
        || PRIVATE_SUFFIXES.iter().any(|s| host.ends_with(s));
    if private {
        return None;
    }
    RelayUrl::parse(hint).ok().map(|u| u.to_string())
}
