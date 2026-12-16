//! Bot-side texts that the core does not provide (seeding, naming, stop).

use nosmon_core::naming::{Candidate, NameRejection};
use nostr_sdk::prelude::{PublicKey, ToBech32};

fn hours_minutes(secs: u64) -> String {
    let m = secs.div_ceil(60);
    if m >= 60 {
        format!("{}時間{}分", m / 60, m % 60)
    } else {
        format!("{m}分")
    }
}

pub fn seeded(doctor: &str) -> String {
    format!(
        "ふぉっふぉっ、この部屋にのすもんのたねをまいたぞい。{doctor}からのお願いじゃ。どんな名前がよいか「なづけ <名前>」で教えておくれ。受付は10分、出そろったら「しめきり」と言ってくれればすぐ決めるぞい"
    )
}

pub enum SeedRefusal {
    HasMonster,
    AlreadySeeding,
    NotEnoughSpeech { have: u32 },
}

pub fn seed_refused(r: &SeedRefusal) -> String {
    match r {
        SeedRefusal::HasMonster => {
            "おや、この部屋にはもうのすもんがおるぞい。家出中なら、帰りを待ってやっておくれ".into()
        }
        SeedRefusal::AlreadySeeding => "あわてるでない、この部屋はもう名前の受付中じゃ".into(),
        SeedRefusal::NotEnoughSpeech { have } => {
            format!("ふむ、まずはこの部屋でもう少しおしゃべりしてから、また声をかけておくれ（この1週間で3回くらい。いまは{have}回じゃな）")
        }
    }
}

pub fn not_seeding() -> String {
    "いまは名前の受付をしておらんよ。まずは「たねまき」からじゃ".into()
}

pub fn name_rejected(r: NameRejection) -> String {
    match r {
        NameRejection::Empty => "名前は「なづけ <名前>」の形で書くのじゃ".into(),
        NameRejection::TooLong => "名前は12文字までにしておくれ。長いと呼びにくいでのう".into(),
        NameRejection::Url => "URLは名前にはできんのう".into(),
        NameRejection::Mention => "メンションは名前にはできんのう".into(),
        NameRejection::Banned => "すまんが、その名前は使えんのじゃ".into(),
    }
}

pub fn candidates(list: &[&Candidate], remaining: u64) -> String {
    let names: Vec<String> = list
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}. {}", i + 1, c.name))
        .collect();
    format!(
        "うむ、受け取ったぞい。いま出ている名前（{}こ）：{}。しめきりまであと {} じゃ。出そろったら「しめきり」と言っておくれ",
        list.len(),
        names.join(" / "),
        hours_minutes(remaining)
    )
}

/// Who proposed what, as mentions (`nostr:npub… name`) so clients show names.
fn readable_list(list: &str) -> String {
    list.lines()
        .map(|line| {
            let (pk, name) = line.split_once('\t').unwrap_or((line, ""));
            let who = PublicKey::from_hex(pk)
                .ok()
                .and_then(|k| k.to_bech32().ok())
                .map_or_else(|| pk.to_owned(), |n| format!("nostr:{n}"));
            format!("・{name}（{who}）")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn draw_published(list: &str) -> String {
    let list = readable_list(list);
    format!(
        "名前の受付はここまでじゃ。集まった名前はこれじゃ：\n{list}\nさあ、だれかひとこと話しておくれ。その声で、どの名前になるかが決まるぞい"
    )
}

pub fn naming_extended() -> String {
    "ふむ、まだ名前がひとつも来ておらんのう。あと10分待つとしよう。「なづけ <名前>」で教えておくれ"
        .into()
}

pub fn naming_cancelled() -> String {
    "名前が集まらなんだか……。残念じゃが、このたねまきはなかったことにするぞい".into()
}

pub fn close_without_names() -> String {
    "まだ名前がひとつも来ておらんぞい。まず「なづけ <名前>」で教えておくれ".into()
}

/// Birth announcement: mentions the new nosmon so people can talk to it,
/// with its picture on its own line (clients show it inline).
pub fn born(name: &str, npub: &str, picture: &str) -> String {
    let picture = if picture.is_empty() {
        String::new()
    } else {
        format!("\n{picture}")
    };
    format!(
        "決まったぞい！ 名前は「{name}」じゃ！ ほれ、たまごが生まれた。nostr:{npub} に「あたためる」と言ってやっておくれ（ただ「あたためる」と言うだけでもよいぞ）{picture}"
    )
}

pub fn stopped() -> String {
    "あいわかった。わしはこの部屋ではもう動かないことにするぞい".into()
}

pub fn stop_refused() -> String {
    "「とめて」は部屋を作った人だけが言えるのじゃ".into()
}

pub fn not_here(name: &str) -> String {
    format!("{name}はいまこの部屋にいないよ")
}

pub fn dex(species: &[String]) -> String {
    if species.is_empty() {
        return "図鑑はまだからっぽじゃ。研究はこれからじゃのう".into();
    }
    format!("わしの図鑑（{}種）：{}", species.len(), species.join(" / "))
}

pub fn pickup_counted(name: &str, have: usize, need: usize) -> String {
    format!("{name}をおむかえに来た人：{have}人／{need}人")
}

pub fn pickup_refused() -> String {
    "おむかえできるのは、元のおうちの部屋でさいきん話した人だけだよ".into()
}

pub fn lab_pickup_from_room() -> String {
    "研究所からのおむかえは、自分たちの部屋で言ってね".into()
}

pub fn lab_pickup_refused() -> String {
    "おむかえできるのは、この部屋でさいきん話した人だけだよ".into()
}

pub fn room_taken(name: &str) -> String {
    format!("この部屋にはもうほかののすもんがいるから、{name}は来られないよ")
}

pub fn adopt_counted(name: &str, have: usize, need: usize) -> String {
    format!("{name}をこの部屋にむかえたい人：{have}人／{need}人")
}

pub fn adopted(name: &str) -> String {
    format!("{name}は研究所から新しいおうちに引っこしてきた！ これからよろしくね")
}

pub fn send_home_counted(name: &str, have: usize, need: usize) -> String {
    format!("{name}を見送る人：{have}人／{need}人")
}

pub fn send_home_refused() -> String {
    "おかえりを言えるのは、この部屋でさいきん話した人だけだよ".into()
}

pub fn about(name: &str, doctor: &str) -> String {
    format!("{doctor}の研究所から来たのすもん「{name}」。チャットの部屋でみんなに育てられているよ")
}

pub fn doctor_about() -> String {
    "のすもんの研究をしておる博士じゃ。部屋で「@博士 たねまき」と声をかければ、のすもんのたまごを届けに行くぞい。くわしくは「@博士 ヘルプ」じゃ。".into()
}

pub fn lab_about(doctor: &str) -> String {
    format!("{doctor}の研究所じゃ。家出したのすもんや、迎えの来ないのすもんがここで暮らしておる。気軽にのぞいていっておくれ。")
}

pub fn seed_zap_ask(sats: u64) -> String {
    format!("たねまきには研究費がちと要るのじゃ。この返事に {sats} sats を zap しておくれ。届いたら名前を集め始めるぞい（1日のあいだ待っておる）")
}

pub fn seed_zap_unavailable() -> String {
    "すまんのう、いまはたねまきの準備ができておらんのじゃ。少ししてから、また頼んでおくれ".into()
}

pub fn seed_zap_thanks() -> String {
    "zap ありがとう！ 研究費、たしかに受け取ったぞい".into()
}

pub fn seed_zap_late(r: &SeedRefusal) -> String {
    format!("zap ありがとう。じゃが、{}", seed_refused(r))
}
