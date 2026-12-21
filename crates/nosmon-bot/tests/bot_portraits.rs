mod common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use common::kit::Kit;
use common::mock_http::start_blossom;
use nosmon_art::{clean_portrait, render_png, Stage};
use nosmon_bot::entry::Entry;
use nosmon_bot::portrait::{portrait_path, PortraitMaker};
use nosmon_bot::world::World;
use nosmon_core::clock::{HOUR, MINUTE};

/// Makes a plain ring portrait and counts its calls; fails when `fail`.
struct FakeMaker {
    calls: Arc<AtomicUsize>,
    fail: bool,
}

impl PortraitMaker for FakeMaker {
    fn make(&self, _drawing: &[u8]) -> anyhow::Result<Vec<u8>> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        anyhow::ensure!(!self.fail, "generator broke");
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><rect width="100" height="100" fill="#fff"/><circle cx="50" cy="50" r="{}" fill="#e080a0"/></svg>"##,
            20 + n
        );
        Ok(clean_portrait(&render_png(&svg, 200)?)?)
    }
}

fn maker(k: &mut Kit, fail: bool) -> Arc<AtomicUsize> {
    let calls = Arc::new(AtomicUsize::new(0));
    let m = FakeMaker {
        calls: calls.clone(),
        fail,
    };
    k.bot.set_portrait_maker(Some(Arc::new(m)));
    calls
}

/// Drains until no portrait is being made.
fn wait_portrait(k: &mut Kit) {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let out = k.bot.drain();
        k.out.extend(out);
        if !k.bot.portrait_running() {
            return;
        }
        assert!(Instant::now() < deadline, "portrait never finished");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn portraits(k: &Kit) -> Vec<Entry> {
    let entries = k.bot.db.entries().unwrap();
    entries
        .into_iter()
        .filter(|e| matches!(e, Entry::Portrait { .. }))
        .collect()
}

#[test]
fn hatching_makes_a_portrait_shown_in_its_own_words_and_used_for_pictures() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, _store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let calls = maker(&mut k, false);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    assert_eq!(calls.load(Ordering::SeqCst), 0, "no portrait of an egg");
    k.advance(49 * HOUR);
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Larva);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let logged = portraits(&k);
    let Some(Entry::Portrait {
        monster,
        stage,
        sha256,
        url: purl,
        ..
    }) = logged.first()
    else {
        panic!("no portrait logged")
    };
    assert_eq!((monster.as_str(), stage.as_str()), (id.as_str(), "larva"));
    assert!(portrait_path(&k.bot.config.data_dir, sha256).exists());
    // one post: its own words, the hatching news and the debut picture
    let mpk = k.monster_pk(&id);
    let hatched: Vec<&nostr_sdk::prelude::Event> = k
        .posts()
        .into_iter()
        .filter(|e| e.content.contains("たまごがかえった"))
        .collect();
    assert_eq!(hatched.len(), 1, "the news is posted once");
    let post = hatched[0].clone();
    assert_eq!(post.pubkey, mpk);
    assert!(post.content.starts_with('「'), "{}", post.content);
    assert!(!post.content.contains("codex"), "{}", post.content);
    assert!(post.tags.iter().any(|t| t.kind() == "imeta"));
    let debut_url = post.content.lines().last().unwrap();
    assert!(
        debut_url.starts_with("http") && debut_url != purl,
        "{}",
        post.content
    );
    // kind 0 and the state event show the plain portrait
    let last = |kind: u16| {
        k.events()
            .filter(|e| e.kind.as_u16() == kind)
            .last()
            .unwrap()
            .content
            .clone()
    };
    assert!(last(0).contains(purl.as_str()));
    assert!(last(30831).contains(purl.as_str()));

    // pictures now show the portrait: their key names it
    let who = k.old_user();
    let r = k.tell_replies(&who, &room, &mpk, "あそぶ どろあそび");
    assert!(r[0].content.contains("http"), "{}", r[0].content);
    let keys: Vec<&String> = k.bot.world.action_pictures.keys().collect();
    assert!(
        keys.iter()
            .any(|key| key.contains(&format!("portrait:{sha256}"))),
        "{keys:?}"
    );

    // the log brings it back
    let w = World::replay(&k.bot.db.entries().unwrap());
    assert_eq!(w.portraits.get(&id, "larva").unwrap().sha256, *sha256);

    // the same stage is not made again
    k.advance(11 * MINUTE);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn monsters_without_a_portrait_get_one_quietly_after_start() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, _store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    k.advance(49 * HOUR);
    let posts_before = k.posts().len();
    let calls = maker(&mut k, false);
    k.advance(MINUTE);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let logged = portraits(&k);
    assert_eq!(logged.len(), 1);
    let Entry::Portrait { url: purl, .. } = &logged[0] else {
        unreachable!()
    };
    assert!(
        !k.posts()[posts_before..]
            .iter()
            .any(|e| e.content.contains(purl.as_str())),
        "a backfill is not posted"
    );
    assert!(k.bot.world.portraits.get(&id, "larva").is_some());
}

#[test]
fn without_a_maker_or_when_it_fails_no_portrait_is_logged() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    k.advance(49 * HOUR);
    wait_portrait(&mut k);
    assert!(portraits(&k).is_empty(), "off without a maker");

    let calls = maker(&mut k, true);
    k.advance(MINUTE);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // no new try within 30 minutes of wall time
    k.advance(MINUTE);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(portraits(&k).is_empty());
    assert!(k.bot.world.portraits.get(&id, "larva").is_none());
}

/// URLs of every uploaded drawing (the old way of drawing).
fn drawing_urls(k: &Kit) -> Vec<String> {
    k.bot
        .db
        .entries()
        .unwrap()
        .into_iter()
        .filter_map(|e| match e {
            Entry::Picture { url, .. } => Some(url),
            _ => None,
        })
        .collect()
}

#[test]
fn a_new_stage_never_shows_the_drawing() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, _store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let calls = maker(&mut k, false);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let from = k.events().count();
    k.advance(49 * HOUR);
    // the news waits for the portrait
    assert!(!k
        .posts()
        .iter()
        .any(|e| e.content.contains("たまごがかえった")));
    wait_portrait(&mut k);
    // the larva time is up (without days of neglect in between)
    let m = &mut k.bot.world.monsters.get_mut(&id).unwrap().monster;
    m.times.stage_elapsed = nosmon_core::tick::LARVA_TIME;
    k.say(&owner, &room, "おおきくなるかな");
    let grow_from = k.events().count();
    k.advance(MINUTE);
    assert_eq!(k.bot.world.monsters[&id].monster.stage, Stage::Adult);
    // until the adult portrait is made, the larva's stays
    let larva = k.bot.world.portraits.get(&id, "larva").unwrap().url.clone();
    let events: Vec<_> = k.events().collect();
    let profile = events[grow_from..]
        .iter()
        .find(|e| e.kind.as_u16() == 0)
        .expect("kind 0 after growing up");
    assert!(profile.content.contains(&larva), "{}", profile.content);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let grown: Vec<&nostr_sdk::prelude::Event> = k
        .posts()
        .into_iter()
        .filter(|e| e.content.contains("おとなになった"))
        .collect();
    assert_eq!(grown.len(), 1, "{grown:?}");
    assert!(grown[0].content.starts_with('「'), "{}", grown[0].content);
    assert!(grown[0].tags.iter().any(|t| t.kind() == "imeta"));
    let drawings = drawing_urls(&k);
    assert!(!drawings.is_empty(), "the egg's drawing was uploaded");
    for e in k.events().collect::<Vec<_>>()[from..].iter() {
        for d in &drawings {
            assert!(!e.content.contains(d.as_str()), "drawing in {}", e.content);
        }
    }
}

#[test]
fn when_the_portrait_is_given_up_the_news_goes_out_alone() {
    let mut k = Kit::new();
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    let calls = maker(&mut k, true);
    let from = k.events().count();
    k.advance(49 * HOUR);
    wait_portrait(&mut k);
    assert!(!k
        .posts()
        .iter()
        .any(|e| e.content.contains("たまごがかえった")));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    // the next tries come thirty minutes of wall time apart: give up now
    let gave_up = Entry::PortraitGaveUp {
        monster: id.clone(),
        stage: "larva".into(),
        look: "l".into(),
    };
    k.bot.db.append(k.now(), &gave_up).unwrap();
    k.bot.world.apply(&gave_up);
    k.advance(MINUTE);
    wait_portrait(&mut k);
    let news: Vec<&nostr_sdk::prelude::Event> = k
        .posts()
        .into_iter()
        .filter(|e| e.content.contains("たまごがかえった"))
        .collect();
    assert_eq!(news.len(), 1);
    assert!(!news[0].content.contains("http"), "{}", news[0].content);
    let drawings = drawing_urls(&k);
    for e in k.events().collect::<Vec<_>>()[from..].iter() {
        for d in &drawings {
            assert!(!e.content.contains(d.as_str()), "drawing in {}", e.content);
        }
    }
}

#[test]
fn the_waiting_news_survives_a_restart() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    let (url, _store) = rt.block_on(start_blossom());
    let mut k = Kit::with_blossom(&url);
    let owner = k.old_user();
    let room = k.room(&owner);
    let id = k.hatch(&room, "ミケ");
    // portraits on, but the first try fails; then the bot restarts
    maker(&mut k, true);
    k.advance(49 * HOUR);
    wait_portrait(&mut k);
    let at = k.now();
    k.reopen(at);
    assert!(k.bot.world.portraits.debut(&id).is_some());
    let calls = maker(&mut k, false);
    k.advance(MINUTE);
    wait_portrait(&mut k);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let news: Vec<&nostr_sdk::prelude::Event> = k
        .posts()
        .into_iter()
        .filter(|e| e.content.contains("たまごがかえった"))
        .collect();
    assert_eq!(news.len(), 1);
    assert!(news[0].content.starts_with('「'), "{}", news[0].content);
    assert!(k.bot.world.portraits.debut(&id).is_none());
}
