use nosmon_core::command::{parse_doctor, parse_monster, DoctorCommand as D, MonsterCommand as M};

#[test]
fn monster_command_spellings() {
    let cases = [
        ("nostr:npub1abc ごはん", M::Feed(None)),
        ("@ぽち ゴハン", M::Feed(None)),
        ("/えさ", M::Feed(None)),
        ("！ごはん さかな", M::Feed(Some("さかな".into()))),
        ("ごはん サカナ", M::Feed(Some("さかな".into()))),
        ("FEED Fish", M::Feed(Some("fish".into()))),
        ("ＦＥＥＤ", M::Feed(None)),
        ("あたためる", M::Warm),
        ("ｱﾀﾀﾒﾙ", M::Warm),
        ("warm", M::Warm),
        ("オヤツ", M::Snack),
        ("トイレ", M::Toilet),
        ("toilet", M::Toilet),
        ("おふろ", M::Bath),
        ("/BATH", M::Bath),
        ("あそぶ", M::Play(None)),
        ("Play", M::Play(None)),
        ("あそぶ ドロアソビ", M::Play(Some("どろあそび".into()))),
        ("PLAY Mud", M::Play(Some("mud".into()))),
        ("ステータス", M::Status),
        ("status", M::Status),
        ("おむかえ", M::Pickup),
        ("pickup", M::Pickup),
        ("おかえり", M::SendHome),
        ("sendhome", M::SendHome),
        ("ねむい", M::Unknown("ねむい".into())),
        ("nostr:npub1abc", M::Unknown(String::new())),
    ];
    for (text, want) in cases {
        assert_eq!(parse_monster(text), want, "{text}");
    }
}

#[test]
fn doctor_command_spellings() {
    assert_eq!(parse_doctor("@博士 たねまき"), D::Seed);
    assert_eq!(parse_doctor("/タネマキ"), D::Seed);
    assert_eq!(parse_doctor("SEED"), D::Seed);
    assert_eq!(parse_doctor("なづけ ポチ"), D::Name("ポチ".into()));
    assert_eq!(parse_doctor("name Ｐｏｃｈｉ"), D::Name("Pochi".into()));
    assert_eq!(parse_doctor("ヘルプ"), D::Help);
    assert_eq!(parse_doctor("!help"), D::Help);
    assert_eq!(parse_doctor("ずかん"), D::Dex(String::new()));
    assert_eq!(parse_doctor("ずかん ３"), D::Dex("3".into()));
    assert_eq!(parse_doctor("dex"), D::Dex(String::new()));
    assert_eq!(parse_doctor("とめて"), D::Stop);
    assert_eq!(parse_doctor("STOP"), D::Stop);
    assert_eq!(parse_doctor("こんにちは"), D::Unknown("こんにちは".into()));
}
