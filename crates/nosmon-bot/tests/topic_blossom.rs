mod common;

use nosmon_art::Element;
use nosmon_bot::blossom::{sha256_hex, BlossomClient};
use nosmon_bot::config::TopicConfig;
use nosmon_bot::ratelimit::{CommandLimiter, OncePerMinute};
use nosmon_bot::topic::{decide, topic_examples, EmbedClient, EmbedScorer, HybridScorer};
use nosmon_core::topic::TopicScorer;
use nostr_sdk::prelude::Keys;

use common::mock_http::{start_blossom, start_embed};

#[test]
fn examples_cover_eleven_elements() {
    let ex = topic_examples();
    assert_eq!(ex.len(), 11, "every element except normal");
    assert!(ex.iter().all(|(_, v)| v.len() >= 20));
}

#[tokio::test(flavor = "multi_thread")]
async fn embed_scorer_uses_centroids_and_thresholds() {
    let url = start_embed().await;
    let scorer = tokio::task::spawn_blocking(move || {
        let s = HybridScorer::connect(&url, TopicConfig::default());
        let water = s.score("今日は雨で海も荒れてる");
        let robo = s.score("Rustのコードを書いた");
        let none = s.score("こんにちはみなさん");
        (s.embed.is_some(), water, robo, none)
    })
    .await
    .unwrap();
    assert!(scorer.0, "connected to the mock service");
    assert_eq!(scorer.1.len(), 1);
    assert_eq!(scorer.1[0].0, Element::Water);
    assert_eq!(scorer.2[0].0, Element::Robo);
    assert!(
        scorer.3.is_empty(),
        "below threshold is normal: {:?}",
        scorer.3
    );
}

#[test]
fn decide_requires_threshold_and_margin() {
    let cfg = TopicConfig::default();
    let pick = decide(&[(Element::Fire, 0.60), (Element::Water, 0.50)], cfg);
    assert_eq!(pick, vec![(Element::Fire, 0.60)]);
    assert!(decide(&[(Element::Fire, 0.60), (Element::Water, 0.58)], cfg).is_empty());
    assert!(decide(&[(Element::Fire, 0.44), (Element::Water, 0.10)], cfg).is_empty());
    assert!(EmbedScorer::build(EmbedClient::new("http://127.0.0.1:9"), cfg).is_err());
}

#[test]
fn falls_back_to_keywords_when_service_is_down() {
    let s = HybridScorer::connect("http://127.0.0.1:9", TopicConfig::default());
    assert!(s.embed.is_none());
    let hits = s.score("きょうは雨がふってる");
    assert!(hits.iter().any(|(e, _)| *e == Element::Water));
}

#[tokio::test(flavor = "multi_thread")]
async fn blossom_upload_is_signed_by_monster_key() {
    let (url, store) = start_blossom().await;
    let keys = Keys::generate();
    let pk = keys.public_key().to_hex();
    let png = b"\x89PNG fake".to_vec();
    let hash = sha256_hex(&png);
    let desc = tokio::task::spawn_blocking(move || {
        BlossomClient::new(&url).upload_png(&keys, &png, nosmon_bot::clock::wall_now())
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(desc.sha256, hash);
    assert!(desc.url.ends_with(&format!("{hash}.png")));
    let s = store.lock().unwrap();
    assert_eq!(s.uploads, 1);
    assert_eq!(s.uploaders, vec![pk]);
}

#[test]
fn command_limiter_allows_five_per_minute() {
    let mut l = CommandLimiter::new(5);
    let ok: Vec<bool> = (0..7).map(|i| l.allow("a", 100 + i)).collect();
    assert_eq!(ok, [true, true, true, true, true, false, false]);
    assert!(l.allow("b", 100), "other people are independent");
    assert!(l.allow("a", 161), "window slides");
    let mut once = OncePerMinute::default();
    assert!(once.allow("a", 0));
    assert!(!once.allow("a", 59));
    assert!(once.allow("a", 60));
}
