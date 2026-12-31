use std::path::PathBuf;
use std::sync::Barrier;
use std::thread;

use adapter_memory::contract::{self, expense, person};
use adapter_sqlite::{OpenError, SqliteStore};
use application::{HouseholdStore, PersonAdded};
use rusqlite::Connection;
use tempfile::TempDir;

fn folder() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("household.db");
    (folder, path)
}

#[test]
fn the_store_meets_the_contract() {
    let folder = tempfile::tempdir().unwrap();
    let count = std::cell::Cell::new(0);
    contract::check(|| {
        count.set(count.get() + 1);
        SqliteStore::open(&folder.path().join(format!("{}.db", count.get()))).unwrap()
    });
}

#[test]
fn a_database_of_a_newer_version_is_rejected_and_unchanged() {
    let (_folder, path) = folder();
    let raw = Connection::open(&path).unwrap();
    raw.pragma_update(None, "user_version", 99).unwrap();

    let refused = SqliteStore::open(&path).err().unwrap();
    assert!(
        matches!(
            refused,
            OpenError::Newer {
                found: 99,
                known: 1
            }
        ),
        "{refused}"
    );
    let journal: String = raw
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    assert_eq!(journal, "delete");
}

/// Each thread opens its own store, as separate processes do.
#[test]
fn processes_can_share_the_file() {
    const PROCESSES: u128 = 8;
    const EACH: u128 = 10;
    let (_folder, path) = folder();
    let together = Barrier::new(usize::try_from(PROCESSES).unwrap());
    thread::scope(|scope| {
        for program in 1..=PROCESSES {
            let (path, together) = (&path, &together);
            scope.spawn(move || {
                together.wait();
                let store = SqliteStore::open(path).unwrap();
                let added = store
                    .add_person(&person(program, &format!("P{program}")))
                    .unwrap();
                assert_eq!(added, PersonAdded::Added);
                together.wait();
                for number in 0..EACH {
                    let expense = expense(program * EACH + number, 0, &[program]);
                    assert_eq!(store.add_expense(&expense).unwrap(), None);
                }
            });
        }
    });
    let records = SqliteStore::open(&path).unwrap().records().unwrap();
    assert_eq!(records.people.len(), usize::try_from(PROCESSES).unwrap());
    assert_eq!(
        records.expenses.len(),
        usize::try_from(PROCESSES * EACH).unwrap()
    );
}

/// SQLite can return SQLITE_BUSY when two processes turn on WAL in the same new file. This is rare,
/// so the test needs many rounds.
#[test]
fn processes_can_open_a_new_file_at_the_same_time() {
    for _ in 0..100 {
        let (_folder, path) = folder();
        let together = Barrier::new(8);
        thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    together.wait();
                    SqliteStore::open(&path).unwrap();
                });
            }
        });
    }
}
