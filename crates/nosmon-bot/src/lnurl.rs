//! The doctor's Lightning address (LUD-16): which key signs its zap
//! receipts (`nostrPubkey` of the LNURL pay endpoint, NIP-57).

use std::time::Duration;

use anyhow::{Context, Result};
use nostr_sdk::prelude::PublicKey;

/// `name@domain` → `https://domain/.well-known/lnurlp/name`.
pub fn lnurlp_url(lud16: &str) -> Option<String> {
    let (name, domain) = lud16.trim().split_once('@')?;
    let ok = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    (ok(name) && ok(domain) && domain.contains('.'))
        .then(|| format!("https://{domain}/.well-known/lnurlp/{name}"))
}

/// The zap receipt signer from an LNURL pay response; `None` when the
/// endpoint does not support Nostr zaps.
pub fn provider_from_json(v: &serde_json::Value) -> Option<PublicKey> {
    if v.get("allowsNostr").and_then(|a| a.as_bool()) != Some(true) {
        return None;
    }
    v.get("nostrPubkey")
        .and_then(|p| p.as_str())
        .and_then(|p| PublicKey::from_hex(p).ok())
}

/// Fetches the receipt signer for `lud16` (blocking, 15 s timeout).
pub fn fetch_zap_provider(lud16: &str) -> Result<PublicKey> {
    let url = lnurlp_url(lud16).context("doctor_lud16 is not name@domain")?;
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .new_agent();
    let v: serde_json::Value = agent
        .get(&url)
        .call()
        .context("lnurlp request failed")?
        .body_mut()
        .read_json()
        .context("lnurlp returned bad JSON")?;
    provider_from_json(&v).context("lnurlp does not allow Nostr zaps")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_and_providers() {
        assert_eq!(
            lnurlp_url("doc@pay.example").as_deref(),
            Some("https://pay.example/.well-known/lnurlp/doc")
        );
        assert_eq!(lnurlp_url("doc@localhost"), None);
        assert_eq!(lnurlp_url("a/b@pay.example"), None);
        let key = nostr_sdk::prelude::Keys::generate().public_key();
        let pk = key.to_hex();
        let ok = serde_json::json!({"allowsNostr": true, "nostrPubkey": pk});
        assert_eq!(provider_from_json(&ok), Some(key));
        let no = serde_json::json!({"allowsNostr": false, "nostrPubkey": pk});
        assert!(provider_from_json(&no).is_none());
    }
}
