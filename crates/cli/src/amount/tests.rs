use domain::{Cents, Currency};

use super::{parse, show};

#[test]
fn amounts_are_parsed_with_a_point_or_a_comma() {
    for (text, cents) in [
        ("12.50", 1_250),
        ("12,50", 1_250),
        ("12.5", 1_250),
        ("12", 1_200),
        ("0.01", 1),
        ("007,00", 700),
        ("1000000", 100_000_000),
    ] {
        assert_eq!(parse(text), Ok(Cents(cents)), "{text}");
    }
    for text in [
        "",
        " 1",
        "x",
        "-1",
        "+1",
        ".5",
        "1.",
        "1.234",
        "1,2,3",
        "1.000,00",
        "1e3",
        "1.-5",
        "92233720368547758.08",
        "99999999999999999999",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
}

#[test]
fn amounts_are_formatted_with_two_decimals_and_the_currency() {
    let show = |cents| show(Cents(cents), &Currency::default());
    assert_eq!(show(1_250), "12.50 EUR");
    assert_eq!(show(5), "0.05 EUR");
    assert_eq!(show(-5), "-0.05 EUR");
    assert_eq!(show(0), "0.00 EUR");
}
