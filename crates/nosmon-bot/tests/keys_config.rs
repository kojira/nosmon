use nosmon_bot::config::{parse_blocklist, Config, DEFAULT_DOCTOR_NAME};
use nosmon_bot::keys::monster_keys;
use nosmon_bot::secrets::Secrets;

const LAB: &str = "1111111111111111111111111111111111111111111111111111111111111111";

#[test]
fn monster_keys_are_deterministic_and_distinct() {
    let master = [7u8; 32];
    let a1 = monster_keys(&master, "m1");
    let a2 = monster_keys(&master, "m1");
    let b = monster_keys(&master, "m2");
    let other_master = monster_keys(&[8u8; 32], "m1");
    assert_eq!(a1.public_key(), a2.public_key());
    assert_eq!(a1.secret_key(), a2.secret_key());
    assert_ne!(a1.public_key(), b.public_key());
    assert_ne!(a1.public_key(), other_master.public_key());
}

#[test]
fn monster_keys_match_known_vector() {
    // HKDF-SHA256(salt = none, ikm = 0x00*32, info = "nosmon/test"), computed
    // independently with Python hmac; catches a silent change of derivation.
    let k = monster_keys(&[0u8; 32], "test");
    assert_eq!(
        k.secret_key().to_secret_hex(),
        "c7cf56ec6a2352b7d9d33204975683de323789f6a014b3c975e63a5d5ff85942"
    );
}

#[test]
fn config_defaults() {
    let c = Config::parse(&format!(
        r#"
relays = ["ws://127.0.0.1:1"]
data_dir = "/tmp/x"
key_file = "/tmp/x/keys.toml"
blossom_url = "http://127.0.0.1:2"
embed_url = "http://127.0.0.1:3"
lab_room = "{LAB}"
"#
    ))
    .unwrap();
    assert_eq!(c.doctor_name, DEFAULT_DOCTOR_NAME);
    assert_eq!(c.time_scale, 1.0);
    assert_eq!(c.topic.threshold, 0.45);
    assert_eq!(c.topic.margin, 0.03);
    assert_eq!(c.commands_per_minute, 5);
}

#[test]
fn config_rejects_bad_lab_room() {
    let r = Config::parse(
        r#"
relays = ["ws://127.0.0.1:1"]
data_dir = "/tmp/x"
key_file = "/tmp/x/keys.toml"
blossom_url = "http://127.0.0.1:2"
embed_url = "http://127.0.0.1:3"
lab_room = "nope"
"#,
    );
    assert!(r.is_err());
}

#[test]
fn blocklist_ignores_comments() {
    let v = parse_blocklist("# banned\naaa\n\nbbb # adult\n");
    assert_eq!(v, vec!["aaa", "bbb"]);
}

#[test]
fn secrets_roundtrip_and_redacted() {
    let s = Secrets::generate();
    let text = s.to_toml();
    let back = Secrets::parse(&text).unwrap();
    assert_eq!(back.doctor.public_key(), s.doctor.public_key());
    assert_eq!(back.master_seed, s.master_seed);
    let dbg = format!("{back:?}");
    assert!(!dbg.contains(&hex::encode(s.master_seed)));
    assert!(!dbg.contains("nsec1"));
}

#[test]
fn secrets_errors_do_not_leak() {
    let bad = "doctor_nsec = \"nsec1secretsecret\"\nmaster_seed = \"zz\"\n";
    let err = format!("{:#}", Secrets::parse(bad).unwrap_err());
    assert!(!err.contains("secretsecret"), "{err}");
}

#[cfg(unix)]
#[test]
fn keygen_writes_mode_600_and_load_checks_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = Secrets::generate().write_new(dir.path()).unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600);
    assert!(Secrets::load(&path).is_ok());
    assert!(
        Secrets::generate().write_new(dir.path()).is_err(),
        "no overwrite"
    );
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(Secrets::load(&path).is_err());
}
