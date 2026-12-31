use crate::Invalid;

/// Trims `text` and checks that it has 1 to `max` characters and no control characters.
pub(crate) fn checked(
    text: &str,
    max: usize,
    length: Invalid,
    character: Invalid,
) -> Result<String, Invalid> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > max {
        return Err(length);
    }
    // A line break or a terminal escape sequence would break the output of a list.
    if text.chars().any(char::is_control) {
        return Err(character);
    }
    Ok(text.to_string())
}
