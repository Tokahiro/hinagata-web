use application::PersonAdded;
use domain::{Invalid, Name, Person, PersonId, Uuid};
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension as _, Result, Row, params};

/// The error for a stored value that is not valid in the domain.
pub(crate) fn invalid_value(column: usize) -> impl FnOnce(Invalid) -> rusqlite::Error {
    move |invalid| rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(invalid))
}

pub(crate) fn id(row: &Row<'_>, column: usize) -> Result<Uuid> {
    row.get_ref(column)?
        .as_str()?
        .parse()
        .map_err(invalid_value(column))
}

pub(crate) fn all(connection: &Connection) -> Result<Vec<Person>> {
    connection
        .prepare_cached("SELECT id, name FROM person ORDER BY name_key")?
        .query_map([], person_from)?
        .collect()
}

/// Reads the columns `id, name`.
fn person_from(row: &Row<'_>) -> Result<Person> {
    Ok(Person {
        id: PersonId(id(row, 0)?),
        name: Name::new(row.get_ref(1)?.as_str()?).map_err(invalid_value(1))?,
    })
}

pub(crate) fn add(connection: &Connection, person: &Person) -> Result<PersonAdded> {
    let id = person.id.0.to_string();
    let stored = connection
        .prepare_cached("SELECT id, name FROM person WHERE id = ?1")?
        .query_row([&id], person_from)
        .optional()?;
    if let Some(stored) = stored {
        return Ok(PersonAdded::IdTaken(stored));
    }
    let key = person.name.key();
    let name_taken = connection
        .prepare_cached("SELECT 1 FROM person WHERE name_key = ?1")?
        .exists([&key])?;
    if name_taken {
        return Ok(PersonAdded::NameTaken);
    }
    connection
        .prepare_cached("INSERT INTO person (id, name, name_key) VALUES (?1, ?2, ?3)")?
        .execute(params![id, person.name.as_str(), key])?;
    Ok(PersonAdded::Added)
}
