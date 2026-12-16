//! What a nosmon says itself. Its words are always in 「」; everything else
//! in room posts is narration. How it talks depends on its main type.

use nosmon_art::{Element, Stage};

use crate::monster::{CareKind, Monster};

/// Stock words for one way of talking.
struct Voice {
    /// a cry used by larvae (they cannot talk yet)
    cry: &'static str,
    yum: &'static [&'static str],
    play: &'static [&'static str],
    bath: &'static [&'static str],
    toilet: &'static [&'static str],
    chatter: &'static [&'static str],
}

const NORMAL: Voice = Voice {
    cry: "にゃー",
    yum: &[
        "うまいにゃ！",
        "おいしいにゃ〜",
        "もっと食べたいにゃ",
        "おなかいっぱいにゃ",
    ],
    play: &["たのしいにゃ！", "もういっかいにゃ！", "あそぶの大好きにゃ"],
    bath: &["ぬれるのいやにゃ…", "さっぱりしたにゃ", "ぶるぶるっ…にゃ"],
    toilet: &["すっきりにゃ", "ふう、まにあったにゃ"],
    chatter: &[
        "きょうはなにしてたにゃ？",
        "みんなの声がきこえるとうれしいにゃ",
        "ちょっとねむいにゃ…",
        "あしたもあそぼうにゃ",
    ],
};

const FIRE: Voice = Voice {
    cry: "ぼうっ！",
    yum: &[
        "うまいぜ！ 燃えてきた！",
        "あちち、でもうまいぜ！",
        "もっとくれ！ 火がつくぜ！",
    ],
    play: &[
        "まだまだいけるぜ！",
        "あつくなってきたぜ！",
        "もう一回勝負だぜ！",
    ],
    bath: &[
        "じゅっ…火が消えるぜ…",
        "水はにがてだぜ…",
        "まあ、さっぱりはしたぜ",
    ],
    toilet: &["すっきりだぜ！", "身も心も軽くなったぜ"],
    chatter: &[
        "きょうもあつく行こうぜ！",
        "おまえら元気か？",
        "なんか燃えたりないぜ",
    ],
};

const WATER: Voice = Voice {
    cry: "ぷくぷく",
    yum: &["おいしいぷく〜", "つるっと食べたぷく", "しあわせぷく…"],
    play: &["ぱしゃぱしゃ楽しいぷく！", "もっとあそぶぷく！"],
    bath: &[
        "おふろ大好きぷく〜！",
        "ずっと入っていたいぷく",
        "ぷかぷか…ぷく",
    ],
    toilet: &["すっきりぷく", "ながれていったぷく"],
    chatter: &[
        "みんな、のどかわいてないぷく？",
        "きょうはしっとりした日ぷく",
        "ぷくぷく…ねむいぷく",
    ],
};

const GRASS: Voice = Voice {
    cry: "もさっ",
    yum: &["おいしいもさ〜", "葉っぱがのびそうもさ", "ごちそうさまもさ"],
    play: &["ひなたであそぶの好きもさ", "のびのびしたもさ！"],
    bath: &["水やりみたいで気持ちいいもさ", "しゃきっとしたもさ"],
    toilet: &["土にかえったもさ…", "すっきりもさ"],
    chatter: &[
        "お日さまあったかいもさ",
        "ゆっくりでいいもさ",
        "芽が出そうな気がするもさ",
    ],
};

const THUNDER: Voice = Voice {
    cry: "ピリッ",
    yum: &[
        "うまいビリ！ 充電完了ビリ！",
        "ビリビリくるうまさビリ！",
        "もっと食べるビリ！",
    ],
    play: &["はやくはやくビリ！", "しびれるほど楽しいビリ！"],
    bath: &["水はあぶないビリ！", "ショートしそうビリ…"],
    toilet: &["放電完了ビリ", "すっきりビリ"],
    chatter: &[
        "なんかそわそわするビリ",
        "きょうは調子いいビリ！",
        "静電気がたまってきたビリ",
    ],
};

const WIND: Voice = Voice {
    cry: "ひゅるる",
    yum: &["おいしいひゅう〜", "ふわっと食べたひゅう"],
    play: &["風になったみたいひゅう！", "くるくるまわるひゅう！"],
    bath: &["かわかすのは得意ひゅう", "さっぱりひゅう"],
    toilet: &["すっきり吹きとんだひゅう"],
    chatter: &[
        "どこか遠くに行きたいひゅう",
        "いい風がふいてるひゅう",
        "気まぐれひゅう〜",
    ],
};

const EARTH: Voice = Voice {
    cry: "ずしん",
    yum: &["うまいどす", "腹にずしっときたどす", "おかわりどす"],
    play: &["どっしりあそんだどす", "力がわいてきたどす"],
    bath: &["泥がおちたどす", "まあ、たまにはいいどす"],
    toilet: &["すっきりどす"],
    chatter: &[
        "あわてなくていいどす",
        "地面はあったかいどす",
        "ゆっくりいくどす",
    ],
};

const FLYING: Voice = Voice {
    cry: "ぴよっ",
    yum: &["おいしいぴよ！", "つんつん食べたぴよ", "もっとほしいぴよ"],
    play: &["空までとびそうぴよ！", "ぱたぱた楽しいぴよ！"],
    bath: &["羽がぬれたぴよ…", "ばしゃばしゃ水浴びぴよ"],
    toilet: &["すっきりぴよ"],
    chatter: &[
        "高いところに行きたいぴよ",
        "きょうは空がきれいぴよ",
        "みんな見えてるぴよ〜",
    ],
};

const ROBO: Voice = Voice {
    cry: "ピポ",
    yum: &[
        "エネルギー補給完了デス",
        "オイシイ、ト判定シマシタ",
        "モット ホシイ デス",
    ],
    play: &["タノシイ…コレガ タノシイ デスカ", "遊戯モード 継続希望デス"],
    bath: &["防水機能ヲ 確認中デス…", "サビナイカ シンパイデス"],
    toilet: &["排出完了デス"],
    chatter: &[
        "本日ノ 気分ハ 良好デス",
        "ミナサンノ 会話ヲ 学習中デス",
        "スリープモードニ 入リソウデス",
    ],
};

const ICE: Voice = Voice {
    cry: "ひやっ",
    yum: &["つめたくておいしいひや", "ひんやりうまいひや〜"],
    play: &["すべって楽しいひや！", "きらきらあそんだひや"],
    bath: &["お湯はとけちゃうひや…", "ぬるめでお願いしたいひや"],
    toilet: &["すっきりひや"],
    chatter: &[
        "ちょっと寒いくらいがいいひや",
        "雪ふらないかなひや",
        "ひんやりしてるひや",
    ],
};

const LIGHT: Voice = Voice {
    cry: "きらっ",
    yum: &["おいしくてかがやいちゃうきら！", "しあわせの味きら〜"],
    play: &["まぶしいくらい楽しいきら！", "もっと照らしてあそぶきら"],
    bath: &["ぴかぴかになったきら！", "つやつやきら"],
    toilet: &["すっきりきら"],
    chatter: &[
        "きょうもいい日になるきら",
        "みんなの顔が明るいきら",
        "ちょっと光りすぎたきら",
    ],
};

const DARK: Voice = Voice {
    cry: "…くく",
    yum: &[
        "…わるくない味だ",
        "…もう少しよこせ",
        "…ふん、うまいじゃないか",
    ],
    play: &["…たまにはつきあってやる", "…べつに楽しくなんかない、ふふ"],
    bath: &["…光るほどきれいにするな", "…しずかな水はきらいじゃない"],
    toilet: &["…なにも見るな"],
    chatter: &[
        "…夜はまだか",
        "…おまえたちの声、きらいじゃない",
        "…影がのびてきた",
    ],
};

fn voice(m: &Monster) -> &'static Voice {
    match m.types.primary {
        Some(Element::Fire) => &FIRE,
        Some(Element::Water) => &WATER,
        Some(Element::Grass) => &GRASS,
        Some(Element::Thunder) => &THUNDER,
        Some(Element::Wind) => &WIND,
        Some(Element::Earth) => &EARTH,
        Some(Element::Flying) => &FLYING,
        Some(Element::Robo) => &ROBO,
        Some(Element::Ice) => &ICE,
        Some(Element::Light) => &LIGHT,
        Some(Element::Dark) => &DARK,
        Some(Element::Normal) | None => &NORMAL,
    }
}

fn pick(lines: &[&'static str], roll: u64) -> &'static str {
    lines[(roll % lines.len() as u64) as usize]
}

/// What an egg "says".
const EGG: &[&str] = &["………。", "……。", "…………！", "（ころん）", "（ことっ）"];

/// The monster's own words after a care, already in 「」. An egg is silent,
/// larvae only make a sound; adults and elders talk.
pub fn care_line(m: &Monster, kind: CareKind, roll: u64) -> Option<String> {
    let v = voice(m);
    let line = match m.stage {
        Stage::Egg => pick(EGG, roll).to_owned(),
        Stage::Larva => {
            let n = 2 + (roll % 2) as usize;
            let cry = std::iter::repeat_n(v.cry, n).collect::<Vec<_>>().join("、");
            format!("{cry}！")
        }
        _ => pick(
            match kind {
                CareKind::Feed | CareKind::Snack => v.yum,
                CareKind::Play => v.play,
                CareKind::Bath => v.bath,
                CareKind::Toilet => v.toilet,
                CareKind::Warm => return None,
            },
            roll,
        )
        .to_owned(),
    };
    Some(format!("「{line}」"))
}

/// A line an adult says on its own, already in 「」.
pub fn chatter_line(m: &Monster, roll: u64) -> String {
    format!("「{}」", pick(voice(m).chatter, roll))
}
