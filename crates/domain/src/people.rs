use crate::{Invalid, Uuid, text};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PersonId(pub Uuid);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: PersonId,
    pub name: Name,
}

/// A person's name, trimmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    pub const MAX_CHARACTERS: usize = 40;

    pub fn new(name: &str) -> Result<Self, Invalid> {
        text::checked(
            name,
            Self::MAX_CHARACTERS,
            Invalid::NameLength,
            Invalid::NameCharacter,
        )
        .map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The lowercase name, for uniqueness and sorting.
    pub fn key(&self) -> String {
        self.0.to_lowercase()
    }
}
