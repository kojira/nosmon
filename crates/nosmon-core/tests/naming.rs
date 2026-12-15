use nosmon_core::naming::{
    candidate_list, draw_index, list_hash, parse_event_id, validate_name, DeadlineOutcome,
    NameRejection, NamingBook, NAMING_WINDOW,
};

const R: &str = "5c83a5e1a4f2b9d7c3e6a8b0f1d2c4e6a7b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3";

#[test]
fn draw_is_reproducible() {
    let mut book = NamingBook::open(100);
    book.submit("alice", "ぽち", 110).unwrap();
    book.submit("bob", "たま", 120).unwrap();
    book.submit("carol", "Ｍｏｃｈｉ", 130).unwrap();
    book.submit("alice", "ぽちぽち", 140).unwrap();
    let DeadlineOutcome::Draw { list, hash } = book.close() else {
        panic!("expected draw");
    };
    assert_eq!(list, "bob\tたま\ncarol\tMochi\nalice\tぽちぽち");
    assert_eq!(hash, list_hash(&list));
    let r = parse_event_id(R).unwrap();
    let a = draw_index(&hash, &r, 3);
    assert_eq!(a, draw_index(&hash, &r, 3));
    assert!(a < 3);
    // Recompute independently from the published list.
    let again = list_hash(&candidate_list(&book.ordered()));
    assert_eq!(draw_index(&again, &r, 3), a);
    // int(sha256(bytes(64)), big-endian) % 7, computed with Python hashlib.
    assert_eq!(draw_index(&[0; 32], &[0; 32], 7), 2);
}

#[test]
fn empty_book_extends_once_then_cancels() {
    let mut book = NamingBook::open(0);
    assert!(!book.is_open(NAMING_WINDOW));
    assert_eq!(
        book.close(),
        DeadlineOutcome::Extended {
            deadline: 2 * NAMING_WINDOW
        }
    );
    assert!(book.is_open(NAMING_WINDOW));
    assert_eq!(book.close(), DeadlineOutcome::Cancelled);
}

#[test]
fn name_validation() {
    assert_eq!(validate_name(""), Err(NameRejection::Empty));
    assert_eq!(
        validate_name("あいうえおかきくけこさしす"),
        Err(NameRejection::TooLong)
    );
    assert_eq!(
        validate_name("あいうえおかきくけこさし")
            .unwrap()
            .chars()
            .count(),
        12
    );
    assert_eq!(validate_name("https://x.jp"), Err(NameRejection::Url));
    assert_eq!(validate_name("nostr:npub1x"), Err(NameRejection::Mention));
    assert_eq!(validate_name("@bob"), Err(NameRejection::Mention));
    assert_eq!(validate_name("シネ"), Err(NameRejection::Banned));
}
