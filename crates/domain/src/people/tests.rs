use crate::{Invalid, Name};

#[test]
fn a_name_is_trimmed_and_has_1_to_40_printable_characters() {
    assert_eq!(Name::new("  Anna Maria ").unwrap().as_str(), "Anna Maria");
    // Characters count, not bytes.
    assert!(Name::new(&"\u{fc}".repeat(40)).is_ok());
    assert_eq!(Name::new(" \t "), Err(Invalid::NameLength));
    assert_eq!(Name::new(&"a".repeat(41)), Err(Invalid::NameLength));
    assert_eq!(Name::new("An\u{1b}[31mna"), Err(Invalid::NameCharacter));
}

#[test]
fn the_key_ignores_case() {
    let key = |name| Name::new(name).unwrap().key();
    assert_eq!(key("J\u{dc}RGEN"), key("j\u{fc}rgen"));
    assert_ne!(key("Anna"), key("Anne"));
}
