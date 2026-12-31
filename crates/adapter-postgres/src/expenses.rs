use std::collections::BTreeMap;

use domain::{Cents, Expense, ExpenseId, NewExpense, PersonId, Timestamp, Uuid};
use tokio_postgres::{Row, Transaction};

use crate::Result;
use crate::people::{id, uuid};

pub(crate) async fn all(client: &Transaction<'_>) -> Result<Vec<Expense>> {
    let mut shares = BTreeMap::<Uuid, Vec<PersonId>>::new();
    for row in client
        .query("SELECT expense, person FROM expense_share", &[])
        .await?
    {
        shares
            .entry(id(&row, 0)?)
            .or_default()
            .push(PersonId(id(&row, 1)?));
    }
    client
        .query(
            "SELECT id, what, cents, paid_by, added_at FROM expense
             ORDER BY added_at DESC, id DESC",
            &[],
        )
        .await?
        .iter()
        .map(|row| expense_from(row, shares.remove(&id(row, 0)?).unwrap_or_default()))
        .collect()
}

/// Adds `expense`, or returns the stored one with the same id.
pub(crate) async fn add(client: &Transaction<'_>, expense: &Expense) -> Result<Option<Expense>> {
    let id = uuid(expense.id().0);
    loop {
        let added = client
            .execute(
                "INSERT INTO expense (id, what, cents, paid_by, added_at)
             VALUES ($1, $2, $3, $4, $5) ON CONFLICT (id) DO NOTHING",
                &[
                    &id,
                    &expense.what(),
                    &expense.cents().0,
                    &uuid(expense.paid_by().0),
                    &expense.added_at().0,
                ],
            )
            .await?;
        if added > 0 {
            break;
        }
        if let Some(stored) = find(client, id).await? {
            return Ok(Some(stored));
        }
        // Another server deleted it between the two statements, so the id is free again.
    }
    let shared_by: Vec<_> = expense.shared_by().iter().map(|one| uuid(one.0)).collect();
    client
        .execute(
            "INSERT INTO expense_share (expense, person) SELECT $1, unnest($2::uuid[])",
            &[&id, &shared_by],
        )
        .await?;
    Ok(None)
}

pub(crate) async fn remove(client: &Transaction<'_>, id: ExpenseId) -> Result<bool> {
    let removed = client
        .execute("DELETE FROM expense WHERE id = $1", &[&uuid(id.0)])
        .await?;
    Ok(removed > 0)
}

/// `FOR SHARE` stops another server from deleting the expense before its shares are read.
async fn find(client: &Transaction<'_>, wanted: uuid::Uuid) -> Result<Option<Expense>> {
    let Some(row) = client
        .query_opt(
            "SELECT id, what, cents, paid_by, added_at FROM expense WHERE id = $1 FOR SHARE",
            &[&wanted],
        )
        .await?
    else {
        return Ok(None);
    };
    let shared_by = client
        .query(
            "SELECT person FROM expense_share WHERE expense = $1",
            &[&wanted],
        )
        .await?
        .iter()
        .map(|row| id(row, 0).map(PersonId))
        .collect::<Result<_>>()?;
    expense_from(&row, shared_by).map(Some)
}

/// Reads the columns `id, what, cents, paid_by, added_at`.
fn expense_from(row: &Row, shared_by: Vec<PersonId>) -> Result<Expense> {
    let new = NewExpense {
        id: ExpenseId(id(row, 0)?),
        what: row.try_get(1)?,
        cents: Cents(row.try_get(2)?),
        paid_by: PersonId(id(row, 3)?),
        shared_by,
    };
    Ok(Expense::new(new, Timestamp(row.try_get(4)?))?)
}
