//! The doctor's dex replies. Internal species keys never appear.

use nosmon_core::dex::{dex_species, DexSpecies, DexView};

/// A found species as listed: the representative monster's name, the room
/// name when known, and the date ("12/16").
pub struct DexLine<'a> {
    pub species: &'a DexSpecies,
    pub monster: Option<String>,
    pub room: Option<String>,
    pub date: String,
}

fn found_by(l: &DexLine) -> String {
    let who: Vec<&str> = [l.monster.as_deref(), l.room.as_deref()]
        .into_iter()
        .flatten()
        .chain([l.date.as_str()])
        .collect();
    who.join("、")
}

/// The list of one view: progress, the found species in number order, and
/// one hint (picked by `roll`) for a species not found yet.
pub fn dex_page(view: DexView, lines: &[DexLine], roll: u64) -> String {
    let total = dex_species().len();
    if lines.is_empty() {
        return match view {
            DexView::All => "図鑑はまだからっぽじゃ。部屋でわしに「たねまき」と頼んで、最初の子を見つけておくれ".into(),
            DexView::Room => "この部屋の子は、まだ図鑑に載っておらんのう。「たねまき」から始めてみるのじゃ".into(),
            DexView::Mine => "おぬしがお世話した子は、まだ図鑑に載っておらんのう。あたためたり、ごはんをあげたりしてみるのじゃ".into(),
        };
    }
    let title = match view {
        DexView::All => "のすもん図鑑",
        DexView::Room => "この部屋の図鑑",
        DexView::Mine => "おぬしの図鑑",
    };
    let mut out = vec![format!("{title} {}/{total} 種 見つけた", lines.len())];
    out.extend(
        lines
            .iter()
            .map(|l| format!("{} {}（{}）", l.species.number(), l.species.ja, found_by(l))),
    );
    let missing: Vec<&DexSpecies> = dex_species()
        .iter()
        .filter(|s| !lines.iter().any(|l| l.species.key == s.key))
        .collect();
    if missing.is_empty() {
        out.push("ぜんぶ見つけたとは、たいしたものじゃ！".into());
    } else {
        let hint = &missing[(roll % missing.len() as u64) as usize].hint;
        out.push(format!(
            "まだ見つかっていない子が {} 種おるぞ。ヒント：{hint}",
            missing.len()
        ));
    }
    out.join("\n")
}

/// "ずかん 3": one species of everyone's dex. `found` is its first find.
pub fn dex_species_text(s: &DexSpecies, found: Option<&DexLine>) -> String {
    let head = format!("{} {}", s.number(), s.ja);
    match found {
        Some(l) => {
            let first = match (&l.monster, &l.room) {
                (Some(m), Some(r)) => format!("最初に見つかったのは「{r}」の{m}じゃ（{}）", l.date),
                (Some(m), None) => format!("最初に見つかったのは{m}じゃ（{}）", l.date),
                _ => format!("最初に見つかったのは {} じゃ", l.date),
            };
            format!("{head}\n{}\n{first}", s.about)
        }
        None => format!("{head}\nまだ見つかっておらん。ヒント：{}", s.hint),
    }
}

/// "ずかん <unknown word>".
pub fn dex_unknown(word: &str) -> String {
    format!("ふむ、「{word}」という子は図鑑におらんのう。「ずかん 3」のように番号か、名前で聞いておくれ。「ずかん へや」でこの部屋の、「ずかん わたし」でおぬしの図鑑じゃ")
}

/// Posted right after the evolution that found a new species.
pub fn dex_new_species(s: &DexSpecies) -> String {
    format!("図鑑に新しい子が載ったぞ！{} {}", s.number(), s.ja)
}
