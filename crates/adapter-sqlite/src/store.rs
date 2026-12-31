use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use application::{HouseholdStore, PersonAdded, Records, StoreError};
use domain::{Expense, ExpenseId, Person};
use rusqlite::{Connection, ErrorCode, TransactionBehavior};

use crate::migrations::{OpenError, migrate};
use crate::{expenses, people};

/// How long a call waits while another process writes.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

pub struct SqliteStore(Mutex<Connection>);

impl SqliteStore {
    /// Opens the database at `path`, creates it if necessary, and runs the missing migrations.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let mut connection = Connection::open(path)?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        migrate(&mut connection)?;
        connection.pragma_update(None, "foreign_keys", true)?;
        use_wal(&connection)?;
        Ok(Self(Mutex::new(connection)))
    }

    /// A poisoned lock is safe to use: the panic has rolled back the transaction.
    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes the write lock at the start, so that the transaction cannot fail when it first writes.
    fn write<T>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, StoreError> {
        self.transaction(TransactionBehavior::Immediate, work)
    }

    /// All queries in `work` see the same snapshot.
    fn read<T>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, StoreError> {
        self.transaction(TransactionBehavior::Deferred, work)
    }

    fn transaction<T>(
        &self,
        behavior: TransactionBehavior,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T>,
    ) -> Result<T, StoreError> {
        let mut connection = self.lock();
        let transaction = connection
            .transaction_with_behavior(behavior)
            .map_err(StoreError::new)?;
        let result = work(&transaction).map_err(StoreError::new)?;
        transaction.commit().map_err(StoreError::new)?;
        Ok(result)
    }
}

/// Turns on WAL, so that readers and a writer do not block each other. SQLite ignores the busy
/// timeout here: while another process opens the same new file, it returns SQLITE_BUSY immediately.
/// The test `processes_can_open_a_new_file_at_the_same_time` shows it.
fn use_wal(connection: &Connection) -> rusqlite::Result<()> {
    let start = Instant::now();
    loop {
        match connection.pragma_update(None, "journal_mode", "WAL") {
            Err(error)
                if error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
                    && start.elapsed() < BUSY_TIMEOUT =>
            {
                thread::sleep(Duration::from_millis(5));
            }
            result => return result,
        }
    }
}

impl HouseholdStore for SqliteStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        self.read(people::all)
    }

    fn add_person(&self, person: &Person) -> Result<PersonAdded, StoreError> {
        self.write(|connection| people::add(connection, person))
    }

    fn records(&self) -> Result<Records, StoreError> {
        self.read(|connection| {
            Ok(Records {
                people: people::all(connection)?,
                expenses: expenses::all(connection)?,
            })
        })
    }

    fn add_expense(&self, expense: &Expense) -> Result<Option<Expense>, StoreError> {
        self.write(|connection| expenses::add(connection, expense))
    }

    fn remove_expense(&self, id: ExpenseId) -> Result<bool, StoreError> {
        self.write(|connection| expenses::remove(connection, id))
    }
}
