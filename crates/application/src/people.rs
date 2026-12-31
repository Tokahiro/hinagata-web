use domain::{Name, Person, PersonId};

use crate::{Error, PersonAdded, UseCases};

impl UseCases {
    pub fn people(&self) -> Result<Vec<Person>, Error> {
        Ok(self.store.people()?)
    }

    /// The caller chooses the id, so it can safely retry: the same id and name return the stored
    /// person, another name is a conflict.
    pub fn add_person(&self, id: PersonId, name: &str) -> Result<Person, Error> {
        let person = Person {
            id,
            name: Name::new(name)?,
        };
        match self.store.add_person(&person)? {
            PersonAdded::Added => Ok(person),
            PersonAdded::NameTaken => Err(Error::NameTaken(person.name)),
            PersonAdded::IdTaken(stored) if stored == person => Ok(stored),
            PersonAdded::IdTaken(_) => Err(Error::Conflict),
        }
    }
}
