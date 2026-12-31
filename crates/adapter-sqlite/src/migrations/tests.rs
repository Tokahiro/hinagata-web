use rusqlite::Connection;

use super::{MIGRATIONS, OpenError, apply, migrate};

/// SQLite cannot alter a column, so the migration replaces the table.
const REBUILD: &str = "
    CREATE TABLE new_expense (
        id TEXT PRIMARY KEY, what TEXT NOT NULL, cents INTEGER NOT NULL CHECK (cents > 0),
        paid_by TEXT NOT NULL REFERENCES person (id), added_at INTEGER NOT NULL
    ) STRICT, WITHOUT ROWID;
    INSERT INTO new_expense SELECT * FROM expense;
    DROP TABLE expense;
    ALTER TABLE new_expense RENAME TO expense;";

fn with_an_expense() -> Connection {
    let mut connection = Connection::open_in_memory().unwrap();
    migrate(&mut connection).unwrap();
    connection
        .execute_batch(
            "INSERT INTO person VALUES ('a', 'Anna', 'anna');
             INSERT INTO expense VALUES ('e', 'Dinner', 1250, 'a', 0);
             INSERT INTO expense_share VALUES ('e', 'a');",
        )
        .unwrap();
    connection
}

fn shares(connection: &Connection) -> i64 {
    let count = "SELECT COUNT(*) FROM expense_share";
    connection.query_row(count, [], |row| row.get(0)).unwrap()
}

#[test]
fn rebuilding_a_table_keeps_the_rows_that_reference_it() {
    let mut connection = with_an_expense();
    // The store turns foreign keys on after `migrate`.
    connection
        .pragma_update(None, "foreign_keys", true)
        .unwrap();
    migrate(&mut connection).unwrap();
    apply(&mut connection, &[MIGRATIONS, &[REBUILD]].concat()).unwrap();
    assert_eq!(shares(&connection), 1);
}

#[test]
fn a_migration_that_breaks_a_foreign_key_is_rolled_back() {
    let mut connection = with_an_expense();
    let steps = [MIGRATIONS, &["DELETE FROM person"]].concat();
    let refused = apply(&mut connection, &steps).unwrap_err();
    assert!(matches!(refused, OpenError::Dangling), "{refused}");
    let people = "SELECT COUNT(*) FROM person";
    let people: i64 = connection.query_row(people, [], |row| row.get(0)).unwrap();
    assert_eq!(people, 1);
}
