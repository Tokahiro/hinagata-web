use domain::{Cents, Currency};

#[cfg(test)]
mod tests;

/// The cents in "12", "12.5", "12.50" or "12,50".
pub(crate) fn parse(text: &str) -> Result<Cents, String> {
    cents(text)
        .map(Cents)
        .ok_or_else(|| "write it as 12.50 or 12,50".to_string())
}

fn cents(text: &str) -> Option<i64> {
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    let (whole, part) = match text.split_once(['.', ',']) {
        Some((whole, part)) if digits(part) && part.len() <= 2 => (whole, format!("{part:0<2}")),
        Some(_) => return None,
        None => (text, "00".to_string()),
    };
    if !digits(whole) {
        return None;
    }
    whole
        .parse::<i64>()
        .ok()?
        .checked_mul(100)?
        .checked_add(part.parse().ok()?)
}

/// Such as "-12.50 EUR".
pub(crate) fn show(cents: Cents, currency: &Currency) -> String {
    let sign = if cents.0 < 0 { "-" } else { "" };
    let cents = cents.0.unsigned_abs();
    format!("{sign}{}.{:02} {currency}", cents / 100, cents % 100)
}
