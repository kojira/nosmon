//! Bot-side texts that the core does not provide (seeding, naming, stop).

use nosmon_core::naming::{Candidate, NameRejection};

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
        "ふぉっふぉっ、この部屋にのすもんのたねをまいたぞい。{doctor}からのお願いじゃ。どんな名前がよいか「なづけ <名前>」で教えておくれ。受付は最初の候補から6時間じゃよ"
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
            format!("ふむ、この部屋で直近7日に3回は話してから、また声をかけておくれ（いまは{have}回じゃな）")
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
        "うむ、受け取ったぞい。名前の候補（{}件）：{}。締め切りまであと {} じゃ",
        list.len(),
        names.join(" / "),
        hours_minutes(remaining)
    )
}

pub fn draw_published(list: &str, hash: &str) -> String {
    format!(
        "名前の受付はここまでじゃ。候補の一覧（作成順、pubkey<TAB>名前）：\n{list}\nH = {hash}\nこれから10分間にこの部屋で出た発言の event id を小さい順につなげて SHA256 したものを R とし、SHA256(H‖R) mod 件数 で決めるぞい。10分間に発言がなければ、次の発言から10分間を使う。さあ、みなで話しておくれ"
    )
}

pub fn naming_extended() -> String {
    "ふむ、まだ名前の候補がないのう。受付をあと6時間のばすとしよう".into()
}

pub fn naming_cancelled() -> String {
    "名前の候補が集まらなんだか……。残念じゃが、このたねまきはなかったことにするぞい".into()
}

/// Event ids used for R: all of them when few, else the first and last.
fn r_ids(ids: &[String]) -> String {
    match (ids.first(), ids.last()) {
        (Some(first), Some(last)) if ids.len() > 5 => format!("{first} … {last}"),
        _ => ids.join(", "),
    }
}

pub fn born(name: &str, r: &str, ids: &[String], index: usize, count: usize) -> String {
    format!(
        "R = {r}（{}件の発言から：{}）、{count}件の候補から {} 番目が選ばれたぞい。名前は「{name}」じゃ！ ほれ、たまごが生まれた。みなで「あたためる」してやっておくれ",
        ids.len(),
        r_ids(ids),
        index + 1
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
    "おむかえできるのは、元の部屋で直近7日に話した人だけだよ".into()
}

pub fn lab_pickup_from_room() -> String {
    "研究所からのおむかえは、自分たちの部屋で言ってね".into()
}

pub fn lab_pickup_refused() -> String {
    "おむかえできるのは、この部屋で直近7日に話した人だけだよ".into()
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
    "おかえりを言えるのは、この部屋で直近7日に話した人だけだよ".into()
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
    format!("たねまきには研究費がちと要るのじゃ。この返事に {sats} sats を zap しておくれ。届いたら名前の受付を始めるぞい（24時間有効じゃ）")
}

pub fn seed_zap_unavailable() -> String {
    "いまは zap の確認ができんので、たねまきは受け付けていないのじゃ。少ししてから、また頼んでおくれ"
        .into()
}

pub fn seed_zap_thanks() -> String {
    "zap ありがとう！ 研究費、たしかに受け取ったぞい".into()
}

pub fn seed_zap_late(r: &SeedRefusal) -> String {
    format!("zap ありがとう。じゃが、{}", seed_refused(r))
}
