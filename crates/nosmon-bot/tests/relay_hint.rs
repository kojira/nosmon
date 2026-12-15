//! Room relay hints: public `wss://` hosts only, and a total cap.

use nosmon_bot::db::Db;
use nosmon_bot::relay_hint::public_relay_hint;

#[test]
fn public_wss_hosts_are_accepted() {
    for ok in [
        "wss://relay.example.com",
        "wss://yabu.me/",
        "wss://Relay.Example.com:443/path",
    ] {
        assert!(public_relay_hint(ok).is_some(), "{ok}");
    }
    assert_eq!(
        public_relay_hint("wss://yabu.me").as_deref(),
        Some("wss://yabu.me")
    );
}

#[test]
fn private_or_plain_hints_are_rejected() {
    for bad in [
        "ws://relay.example.com",
        "https://relay.example.com",
        "wss://localhost",
        "wss://localhost:7777",
        "wss://foo.localhost",
        "wss://127.0.0.1",
        "wss://127.1",
        "wss://2130706433",
        "wss://0x7f000001",
        "wss://10.0.0.5:8080",
        "wss://192.168.1.10",
        "wss://172.16.0.1",
        "wss://169.254.169.254",
        "wss://8.8.8.8",
        "wss://[::1]",
        "wss://[fe80::1]",
        "wss://[fd00::1]",
        "wss://[2001:db8::1]",
        "wss://printer.local",
        "wss://relay.local.",
        "wss://api.corp.internal",
        "wss://intranet",
        "wss://user:pw@relay.example.com",
        "",
        "not a url",
    ] {
        assert!(public_relay_hint(bad).is_none(), "{bad}");
    }
}

#[test]
fn hints_stop_at_the_total_cap() {
    let dir = tempfile::tempdir().unwrap();
    let db = Db::open(&dir.path().join("db.sqlite3")).unwrap();
    for i in 0..5 {
        let url = format!("wss://r{i}.example.com");
        db.add_room_relay(&format!("room{i}"), &url, 3, 3).unwrap();
    }
    let all: usize = (0..5)
        .map(|i| db.room_relays(&format!("room{i}")).unwrap().len())
        .sum();
    assert_eq!(all, 3);
    // A URL already known can still be listed for another room.
    db.add_room_relay("room4", "wss://r0.example.com", 3, 3)
        .unwrap();
    assert_eq!(db.room_relays("room4").unwrap(), ["wss://r0.example.com"]);
}
