use crate::{Invalid, Uuid};

#[test]
fn ids_are_parsed_and_formatted_with_hyphens() {
    let text = "0190b6a0-1234-7abc-8def-00000000000f";
    let id: Uuid = text.parse().unwrap();
    assert_eq!(id.to_string(), text);
    assert_eq!(text.to_uppercase().parse(), Ok(id));

    for text in [
        "",
        "1",
        "0190b6a012347abc8def00000000000f",
        "0190b6a0-1234-7abc-8def-00000000000g",
        "0190b6a0-1234-7abc-8def-0000000000000",
        "0190b6a0+1234-7abc-8def-00000000000f",
        "+190b6a0-1234-7abc-8def-00000000000f",
        "0190b6a0-1234-7abc-8def-0000000000\u{e9}",
    ] {
        assert_eq!(text.parse::<Uuid>(), Err(Invalid::Id), "{text}");
    }
}
