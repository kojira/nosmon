//! Fixed colour sets. Every creature is painted from one of these, picked by
//! its genome hue, so bodies never end up muddy and patterns never clash.

/// One colour set. Body and belly share a hue; the pattern is a slightly
/// deeper shade of the body; the accent goes on small tips (antenna ball,
/// devil tail tip).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorSet {
    /// Japanese display name.
    pub name: &'static str,
    pub body: u32,
    pub belly: u32,
    pub pattern: u32,
    pub cheek: u32,
    pub accent: u32,
}

const fn set(
    name: &'static str,
    body: u32,
    belly: u32,
    pattern: u32,
    cheek: u32,
    accent: u32,
) -> ColorSet {
    ColorSet {
        name,
        body,
        belly,
        pattern,
        cheek,
        accent,
    }
}

/// All sets, ordered around the hue wheel so neighbouring genome hues get
/// neighbouring colours. Only ココア, ぶどう and ベリー are deep colours.
pub const COLOR_SETS: [ColorSet; 18] = [
    set(
        "いちごミルク",
        0xffc4cf,
        0xfff1f3,
        0xffa8ba,
        0xff7d9c,
        0xff6f91,
    ),
    set("ピーチ", 0xffd2bb, 0xfff2eb, 0xffb799, 0xff8c8c, 0xff9466),
    set("ココア", 0xce9c81, 0xfef4ec, 0xb87856, 0xff9aa2, 0xf5c7a0),
    set(
        "ミルクティー",
        0xfcdab9,
        0xfef5ec,
        0xf8b882,
        0xf7a0a0,
        0xc48f66,
    ),
    set("クリーム", 0xfff0ca, 0xfffaf0, 0xfade9a, 0xffa3a3, 0xf2b84b),
    set("レモン", 0xfff3a6, 0xfffdeb, 0xfae16f, 0xffa07a, 0xf5b82e),
    set("わかくさ", 0xdafbaa, 0xf8feec, 0xbaf87b, 0xff9f9f, 0x7cc251),
    set("メロン", 0xb4fcad, 0xeffeec, 0x87f87d, 0xff9fae, 0x5fbf62),
    set("ミント", 0xaefce0, 0xecfef7, 0x7ff8cd, 0xff9fb4, 0x4fc6a0),
    set("ソーダ", 0xacf1fc, 0xecfcfe, 0x79e5f8, 0xff9fb4, 0x3fb6d0),
    set("そらいろ", 0xb9dbff, 0xebf4ff, 0x95c6f9, 0xff9fb4, 0x5a9de8),
    set("うみ", 0x91b8f8, 0xecf3fe, 0x729cec, 0xff9fb4, 0x4f7bd8),
    set(
        "ラベンダー",
        0xcfc1fc,
        0xf3efff,
        0xaf9cfa,
        0xffa0c0,
        0x8f7be0,
    ),
    set("ぶどう", 0xa98de2, 0xf2ecfe, 0x8f70d4, 0xff9fc4, 0xc9b4f5),
    set("ゆめいろ", 0xedc2fc, 0xfbf1fe, 0xdf9dfa, 0xff96c2, 0xc27ee0),
    set("さくら", 0xffcce2, 0xfff3f8, 0xffb3d1, 0xff7fab, 0xff86b5),
    set("ベリー", 0xee95b2, 0xfeecf2, 0xde769b, 0xff6f8f, 0xffd0de),
    set("バニラ", 0xfff4e6, 0xffffff, 0xffd2bb, 0xff9fa8, 0xffb38a),
];

/// The set for a genome hue (0..360): the wheel is cut into equal slices,
/// one per set.
pub fn color_set_index(hue: u16) -> usize {
    (hue as usize % 360) * COLOR_SETS.len() / 360
}

/// A hue that maps to set `i`, for sample sheets.
pub fn hue_of_set(i: usize) -> u16 {
    ((i % COLOR_SETS.len()) * 360 / COLOR_SETS.len()) as u16 + 1
}
