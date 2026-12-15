//! Zap receipts (NIP-57) that pay for seeding. Pure checks only: the
//! receipt must be signed by the doctor's Lightning provider, point at
//! the doctor's zap request reply, and carry enough sats in both the zap
//! request and the invoice.

use nostr_sdk::prelude::{Event, Kind, PublicKey};

/// A receipt that passed every check.
#[derive(Debug, Clone, PartialEq)]
pub struct SeedZap {
    /// The doctor's reply that was zapped (hex event id).
    pub ask: String,
    /// Who paid (zap request author).
    pub sender: PublicKey,
    pub amount_msat: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ZapReject {
    NotReceipt,
    BadSignature,
    WrongProvider,
    NotToDoctor,
    NoTarget,
    BadRequest,
    TargetMismatch,
    TooSmall,
}

fn tag_value<'a>(event: &'a Event, name: &str) -> Option<&'a str> {
    event
        .tags
        .iter()
        .map(|t| t.as_slice())
        .find(|t| t.first().map(String::as_str) == Some(name) && t.len() > 1)
        .map(|t| t[1].as_str())
}

/// Amount of a BOLT11 invoice in millisatoshis, read from its
/// human-readable part (`ln` + currency + amount + multiplier).
/// `None` when the invoice has no amount or cannot be read.
pub fn bolt11_amount_msat(invoice: &str) -> Option<u64> {
    let invoice = invoice.trim().to_ascii_lowercase();
    let invoice = invoice.strip_prefix("lightning:").unwrap_or(&invoice);
    let hrp = &invoice[..invoice.rfind('1')?];
    let rest = hrp.strip_prefix("ln")?;
    let start = rest.find(|c: char| c.is_ascii_digit())?;
    let amount = &rest[start..];
    let (digits, unit) = match amount.chars().last()? {
        c if c.is_ascii_digit() => (amount, None),
        c => (&amount[..amount.len() - 1], Some(c)),
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u64 = digits.parse().ok()?;
    // 1 BTC = 10^11 msat.
    match unit {
        None => n.checked_mul(100_000_000_000),
        Some('m') => n.checked_mul(100_000_000),
        Some('u') => n.checked_mul(100_000),
        Some('n') => n.checked_mul(100),
        Some('p') if n.is_multiple_of(10) => Some(n / 10),
        _ => None,
    }
}

/// Checks a kind 9735 receipt for a seeding zap of at least `min_msat`
/// to `doctor`, signed by `provider` (the LNURL `nostrPubkey`).
pub fn verify_seed_zap(
    receipt: &Event,
    provider: &PublicKey,
    doctor: &PublicKey,
    min_msat: u64,
) -> Result<SeedZap, ZapReject> {
    if receipt.kind != Kind::ZapReceipt {
        return Err(ZapReject::NotReceipt);
    }
    if receipt.verify().is_err() {
        return Err(ZapReject::BadSignature);
    }
    if receipt.pubkey != *provider {
        return Err(ZapReject::WrongProvider);
    }
    let doctor_hex = doctor.to_hex();
    if tag_value(receipt, "p") != Some(doctor_hex.as_str()) {
        return Err(ZapReject::NotToDoctor);
    }
    let ask = tag_value(receipt, "e").ok_or(ZapReject::NoTarget)?;
    let request: Event = tag_value(receipt, "description")
        .and_then(|d| serde_json::from_str(d).ok())
        .ok_or(ZapReject::BadRequest)?;
    if request.kind != Kind::ZapRequest || request.verify().is_err() {
        return Err(ZapReject::BadRequest);
    }
    if tag_value(&request, "e") != Some(ask) || tag_value(&request, "p") != Some(&doctor_hex) {
        return Err(ZapReject::TargetMismatch);
    }
    let requested: u64 = tag_value(&request, "amount")
        .and_then(|a| a.parse().ok())
        .unwrap_or(0);
    let invoiced = tag_value(receipt, "bolt11")
        .and_then(bolt11_amount_msat)
        .unwrap_or(0);
    if requested < min_msat || invoiced < min_msat {
        return Err(ZapReject::TooSmall);
    }
    Ok(SeedZap {
        ask: ask.to_owned(),
        sender: request.pubkey,
        amount_msat: invoiced,
    })
}
