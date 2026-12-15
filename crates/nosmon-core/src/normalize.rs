//! Text folding used before matching command words.

use unicode_normalization::UnicodeNormalization;

/// NFKC, katakana → hiragana, ASCII/Latin lowercase.
pub fn fold(text: &str) -> String {
    nfkc(text)
        .chars()
        .map(kata_to_hira)
        .flat_map(char::to_lowercase)
        .collect()
}

/// NFKC only (keeps the user's kana and case, used for names).
pub fn nfkc(text: &str) -> String {
    text.nfkc().collect()
}

fn kata_to_hira(c: char) -> char {
    match c {
        '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    }
}

/// Strips mention tokens (`nostr:npub…`, `nostr:nprofile…`, `@name`).
pub fn is_mention(token: &str) -> bool {
    token.starts_with("nostr:") || token.starts_with('@')
}

/// Removes leading "/" and "!" (fullwidth "！" becomes "!" after NFKC).
pub fn strip_prefix(word: &str) -> &str {
    word.trim_start_matches(['/', '!'])
}
