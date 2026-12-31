use application::PersonAdded;
use domain::{Name, Person, PersonId, Uuid};
use tokio_postgres::{Row, Transaction};

use crate::Result;

pub(crate) fn uuid(id: Uuid) -> uuid::Uuid {
    uuid::Uuid::from_u128(id.0)
}

pub(crate) fn id(row: &Row, column: usize) -> Result<Uuid> {
    let id: uuid::Uuid = row.try_get(column)?;
    Ok(Uuid(id.as_u128()))
}

pub(crate) async fn all(client: &Transaction<'_>) -> Result<Vec<Person>> {
    client
        .query("SELECT id, name FROM person ORDER BY name_key", &[])
        .await?
        .iter()
        .map(person_from)
        .collect()
}

/// Inserts first. A check before it could miss a name that another server adds at the same time, and
/// the unique index would then make the insert fail.
pub(crate) async fn add(client: &Transaction<'_>, person: &Person) -> Result<PersonAdded> {
    let id = uuid(person.id.0);
    let added = client
        .execute(
            "INSERT INTO person (id, name, name_key) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            &[&id, &person.name.as_str(), &person.name.key()],
        )
        .await?;
    if added > 0 {
        return Ok(PersonAdded::Added);
    }
    let stored = client
        .query_opt("SELECT id, name FROM person WHERE id = $1", &[&id])
        .await?;
    Ok(match stored {
        Some(row) => PersonAdded::IdTaken(person_from(&row)?),
        None => PersonAdded::NameTaken,
    })
}

/// Reads the columns `id, name`.
fn person_from(row: &Row) -> Result<Person> {
    Ok(Person {
        id: PersonId(id(row, 0)?),
        name: Name::new(row.try_get(1)?)?,
    })
}
