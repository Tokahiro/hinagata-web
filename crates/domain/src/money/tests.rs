use crate::{Currency, Invalid};

#[test]
fn a_currency_has_three_capital_letters() {
    assert_eq!("CHF".parse::<Currency>().unwrap().code(), "CHF");
    assert_eq!(Currency::default().code(), "EUR");
    for code in ["", "eur", "EURO", "E1R", "\u{20ac}"] {
        assert_eq!(code.parse::<Currency>(), Err(Invalid::Currency), "{code}");
    }
}
