//! Seeding zap receipts: invoice amounts and every rejection reason.

use nosmon_bot::zap::{bolt11_amount_msat, verify_seed_zap, ZapReject};
use nostr_sdk::prelude::*;

const ASK: &str = "aa00000000000000000000000000000000000000000000000000000000000001";
// 21 sats = 210n (210 * 100 msat); payload after the last '1' is not read.
const INVOICE_21: &str = "lnbc210n1pjexampleinvoicedata";
const INVOICE_10: &str = "lnbc100n1pjexampleinvoicedata";

struct Parties {
    provider: Keys,
    doctor: Keys,
    sender: Keys,
}

fn parties() -> Parties {
    Parties {
        provider: Keys::generate(),
        doctor: Keys::generate(),
        sender: Keys::generate(),
    }
}

fn request(p: &Parties, ask: &str, msat: u64) -> Event {
    EventBuilder::new(Kind::ZapRequest, "")
        .tag(Tag::custom("p", [p.doctor.public_key().to_hex()]))
        .tag(Tag::custom("e", [ask]))
        .tag(Tag::custom("amount", [msat.to_string()]))
        .tag(Tag::custom("relays", ["wss://relay.example"]))
        .finalize(&p.sender)
        .unwrap()
}

fn receipt(signer: &Keys, p: &Parties, ask: &str, req: &str, bolt11: &str) -> Event {
    EventBuilder::new(Kind::ZapReceipt, "")
        .tag(Tag::custom("p", [p.doctor.public_key().to_hex()]))
        .tag(Tag::custom("e", [ask]))
        .tag(Tag::custom("bolt11", [bolt11]))
        .tag(Tag::custom("description", [req]))
        .finalize(signer)
        .unwrap()
}

fn check(r: &Event, p: &Parties) -> Result<nosmon_bot::zap::SeedZap, ZapReject> {
    verify_seed_zap(r, &p.provider.public_key(), &p.doctor.public_key(), 21_000)
}

#[test]
fn bolt11_amounts() {
    assert_eq!(bolt11_amount_msat(INVOICE_21), Some(21_000));
    assert_eq!(bolt11_amount_msat("lnbc21u1pxyz"), Some(2_100_000));
    assert_eq!(bolt11_amount_msat("lnbc2m1pxyz"), Some(200_000_000));
    assert_eq!(bolt11_amount_msat("lnbc1pxyz"), None, "no amount");
    assert_eq!(bolt11_amount_msat("lnbc210p1pxyz"), Some(21));
    assert_eq!(bolt11_amount_msat("lnbc215p1pxyz"), None, "sub-msat");
    assert_eq!(bolt11_amount_msat("LNTB210N1PXYZ"), Some(21_000));
    assert_eq!(bolt11_amount_msat("nonsense"), None);
}

#[test]
fn accepts_a_good_receipt() {
    let p = parties();
    let req = request(&p, ASK, 21_000).as_json();
    let r = receipt(&p.provider, &p, ASK, &req, INVOICE_21);
    let z = check(&r, &p).unwrap();
    assert_eq!(z.ask, ASK);
    assert_eq!(z.sender, p.sender.public_key());
    assert_eq!(z.amount_msat, 21_000);
}

#[test]
fn rejects_a_receipt_from_someone_else() {
    let p = parties();
    let req = request(&p, ASK, 21_000).as_json();
    let fake = Keys::generate();
    let r = receipt(&fake, &p, ASK, &req, INVOICE_21);
    assert_eq!(check(&r, &p), Err(ZapReject::WrongProvider));
}

#[test]
fn rejects_a_request_for_another_event() {
    let p = parties();
    let other = "bb00000000000000000000000000000000000000000000000000000000000002";
    let req = request(&p, other, 21_000).as_json();
    let r = receipt(&p.provider, &p, ASK, &req, INVOICE_21);
    assert_eq!(check(&r, &p), Err(ZapReject::TargetMismatch));
}

#[test]
fn rejects_too_few_sats_in_request_or_invoice() {
    let p = parties();
    let small = request(&p, ASK, 10_000).as_json();
    let r = receipt(&p.provider, &p, ASK, &small, INVOICE_21);
    assert_eq!(check(&r, &p), Err(ZapReject::TooSmall));
    let req = request(&p, ASK, 21_000).as_json();
    let r = receipt(&p.provider, &p, ASK, &req, INVOICE_10);
    assert_eq!(check(&r, &p), Err(ZapReject::TooSmall));
}

#[test]
fn rejects_a_forged_zap_request() {
    let p = parties();
    let mut req: serde_json::Value =
        serde_json::from_str(&request(&p, ASK, 21_000).as_json()).unwrap();
    // Claim a bigger amount after signing: the id and signature no longer match.
    req["tags"][2][1] = serde_json::json!("99000");
    let r = receipt(&p.provider, &p, ASK, &req.to_string(), INVOICE_21);
    assert_eq!(check(&r, &p), Err(ZapReject::BadRequest));
}

#[test]
fn rejects_a_receipt_to_someone_else() {
    let p = parties();
    let req = request(&p, ASK, 21_000).as_json();
    let mut other = parties();
    other.provider = p.provider.clone();
    let r = receipt(&p.provider, &other, ASK, &req, INVOICE_21);
    assert_eq!(check(&r, &p), Err(ZapReject::NotToDoctor));
}
