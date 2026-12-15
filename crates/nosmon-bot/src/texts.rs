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
        "{doctor}「この部屋でのすもんを育てよう！ 名前を「なづけ <名前>」で教えてね。受付は最初の候補から6時間だよ」"
    )
}

pub enum SeedRefusal {
    HasMonster,
    AlreadySeeding,
    NewAccount,
    NotEnoughSpeech { have: u32 },
}

pub fn seed_refused(r: &SeedRefusal) -> String {
    match r {
        SeedRefusal::HasMonster => {
            "この部屋にはもうのすもんがいるよ（家出中のときも、帰りを待ってね）".into()
        }
        SeedRefusal::AlreadySeeding => "この部屋ではもう名前の受付中だよ".into(),
        SeedRefusal::NewAccount => "アカウントができて7日たってから、もう一度たのんでね".into(),
        SeedRefusal::NotEnoughSpeech { have } => {
            format!("この部屋で直近7日に3回以上話してから、もう一度たのんでね（いま{have}回）")
        }
    }
}

pub fn not_seeding() -> String {
    "いまは名前の受付をしていないよ。まず「たねまき」してね".into()
}

pub fn name_rejected(r: NameRejection) -> String {
    match r {
        NameRejection::Empty => "名前を「なづけ <名前>」の形で書いてね".into(),
        NameRejection::TooLong => "名前は12文字までだよ".into(),
        NameRejection::Url => "URLは名前にできないよ".into(),
        NameRejection::Mention => "メンションは名前にできないよ".into(),
        NameRejection::Banned => "その名前は使えないよ".into(),
    }
}

pub fn candidates(list: &[&Candidate], remaining: u64) -> String {
    let names: Vec<String> = list
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{}. {}", i + 1, c.name))
        .collect();
    format!(
        "名前の候補（{}件）：{}。締め切りまであと {}",
        list.len(),
        names.join(" / "),
        hours_minutes(remaining)
    )
}

pub fn draw_published(list: &str, hash: &str) -> String {
    format!(
        "名前の受付を締め切ったよ。候補の一覧（作成順、pubkey<TAB>名前）：\n{list}\nH = {hash}\nこのあと最初にこの部屋で発言されたメッセージの id を R として、SHA256(H‖R) mod 件数 で決めるよ"
    )
}

pub fn naming_extended() -> String {
    "まだ名前の候補がないので、受付をあと6時間のばすね".into()
}

pub fn naming_cancelled() -> String {
    "名前の候補が集まらなかったので、種まきはなかったことにするね".into()
}

pub fn born(name: &str, r: &str, index: usize, count: usize) -> String {
    format!(
        "R = {r}、{count}件の候補から {} 番目が選ばれたよ。名前は「{name}」！ たまごが生まれた。みんなで「あたためる」してね",
        index + 1
    )
}

pub fn stopped() -> String {
    "わかった、この部屋ではもう動かないね".into()
}

pub fn stop_refused() -> String {
    "「とめて」は部屋を作った人だけが言えるよ".into()
}

pub fn not_here(name: &str) -> String {
    format!("{name}はいまこの部屋にいないよ")
}

pub fn dex(species: &[String]) -> String {
    if species.is_empty() {
        return "図鑑はまだからっぽだよ".into();
    }
    format!("図鑑（{}種）：{}", species.len(), species.join(" / "))
}

pub fn pickup_counted(name: &str, have: usize, need: usize) -> String {
    format!("{name}をおむかえに来た人：{have}人／{need}人")
}

pub fn pickup_refused() -> String {
    "おむかえできるのは、元の部屋で直近7日に話した人だけだよ".into()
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
