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
        0xffbfcb,
        0xfff1f3,
        0xff9db1,
        0xff7d9c,
        0xff6f91,
    ),
    set("ピーチ", 0xffcbb0, 0xfff2ea, 0xffab88, 0xff8c8c, 0xff9466),
    set("ココア", 0xb98a70, 0xf3e0cf, 0x94664e, 0xff9aa2, 0xf5c7a0),
    set(
        "ミルクティー",
        0xecd3bb,
        0xfbf2e8,
        0xd4ab88,
        0xf7a0a0,
        0xc48f66,
    ),
    set("クリーム", 0xfff0c8, 0xfffaf0, 0xf5d78c, 0xffa3a3, 0xf2b84b),
    set("レモン", 0xfff08c, 0xfffbd6, 0xf9d94a, 0xffa07a, 0xf5b82e),
    set("わかくさ", 0xcdeca0, 0xf3fbe4, 0xa9d978, 0xff9f9f, 0x7cc251),
    set("メロン", 0xaee9a8, 0xecfbe8, 0x86d67f, 0xff9fae, 0x5fbf62),
    set("ミント", 0xa8ecd4, 0xeafcf5, 0x7fd9b9, 0xff9fb4, 0x4fc6a0),
    set("ソーダ", 0xa2e4ee, 0xe9fbfd, 0x6fcfe0, 0xff9fb4, 0x3fb6d0),
    set("そらいろ", 0xacd5ff, 0xeaf4ff, 0x84bbf5, 0xff9fb4, 0x5a9de8),
    set("うみ", 0x86aef0, 0xe3edfd, 0x6690e0, 0xff9fb4, 0x4f7bd8),
    set(
        "ラベンダー",
        0xcbbdf7,
        0xf3efff,
        0xa998ec,
        0xffa0c0,
        0x8f7be0,
    ),
    set("ぶどう", 0x9c80d4, 0xece4fa, 0x8063c2, 0xff9fc4, 0xc9b4f5),
    set("ゆめいろ", 0xe7c2f4, 0xfbf1fe, 0xd39ce9, 0xff96c2, 0xc27ee0),
    set("さくら", 0xffcce2, 0xfff3f8, 0xffaccd, 0xff7fab, 0xff86b5),
    set("ベリー", 0xe48aa8, 0xfde6ee, 0xcf6a8e, 0xff6f8f, 0xffd0de),
    set("バニラ", 0xfff4e6, 0xffffff, 0xffd0b8, 0xff9fa8, 0xffb38a),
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
