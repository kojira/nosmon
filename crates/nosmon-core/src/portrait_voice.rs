//! What a monster says when it shows its new portrait, already in 「」.
//! Larvae only make their cry; adults and elders talk in their type's way.

use nosmon_art::{Element, Stage};

use crate::monster::{CareKind, Monster};
use crate::voice::care_line;

fn line(primary: Option<Element>) -> &'static str {
    match primary {
        Some(Element::Fire) => "みてくれ、あたらしいすがただぜ！",
        Some(Element::Water) => "みてみて、あたらしいすがたぷく！",
        Some(Element::Grass) => "みてみて、あたらしいすがたもさ！",
        Some(Element::Thunder) => "みてみて、あたらしいすがたビリ！",
        Some(Element::Wind) => "みてみて、あたらしいすがたひゅう！",
        Some(Element::Earth) => "みてほしいどす、あたらしいすがたどす",
        Some(Element::Flying) => "みてみて、あたらしいすがたぴよ！",
        Some(Element::Robo) => "アタラシイ スガタ デス。ゴラン クダサイ",
        Some(Element::Ice) => "みてみて、あたらしいすがたひや！",
        Some(Element::Light) => "みてみて、あたらしいすがたきら！",
        Some(Element::Dark) => "…あたらしい姿だ。よく見ておけ",
        Some(Element::Normal) | None => "みてみて、あたらしいすがたにゃ！",
    }
}

/// The monster's words with its new portrait. `None` for an egg.
pub fn portrait_line(m: &Monster, roll: u64) -> Option<String> {
    match m.stage {
        Stage::Egg => None,
        Stage::Larva => care_line(m, CareKind::Feed, roll),
        Stage::Adult | Stage::Elder => Some(format!("「{}」", line(m.types.primary))),
    }
}

#[cfg(test)]
mod tests {
    use super::portrait_line;
    use crate::monster::Monster;
    use nosmon_art::{Genome, Stage};

    #[test]
    fn the_portrait_line_is_in_its_own_voice() {
        let mut m = Monster::new_egg("x", "ミケ", Genome::from_seed(1), "r", 0);
        assert_eq!(portrait_line(&m, 0), None);
        m.stage = Stage::Larva;
        let cry = portrait_line(&m, 0).unwrap();
        assert!(cry.starts_with('「') && cry.ends_with('」'), "{cry}");
        m.stage = Stage::Adult;
        assert_eq!(
            portrait_line(&m, 0).unwrap(),
            "「みてみて、あたらしいすがたにゃ！」"
        );
    }
}
