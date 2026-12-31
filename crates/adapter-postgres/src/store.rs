use std::sync::LazyLock;
use std::time::Duration;

use application::{HouseholdStore, PersonAdded, Records, StoreError};
use deadpool_postgres::Pool;
use domain::{Expense, ExpenseId, Person};
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;
use tokio_postgres::{IsolationLevel, Transaction};

use crate::connect::pool;
use crate::migrations::{OpenError, migrate};
use crate::{Failure, Result, expenses, people};

/// For one call of the store: getting a connection, all statements and the commit.
const CALL_TIMEOUT: Duration = Duration::from_secs(10);

/// Runs the connections of all stores. It is static because dropping a runtime panics in async
/// code.
static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("postgres")
        .enable_all()
        .build()
        .expect("the operating system can start a thread")
});

/// `open` and every call block the thread. In async code, call them inside `spawn_blocking`.
pub struct PostgresStore {
    pool: Pool,
}

impl PostgresStore {
    /// Connects to the database at `url` and brings its tables up to date.
    pub fn open(url: &str) -> Result<Self, OpenError> {
        let pool = pool(url)?;
        RUNTIME.block_on(async {
            let mut client = timeout(CALL_TIMEOUT, pool.get())
                .await
                .map_err(|_| OpenError::Timeout)??;
            migrate(&mut client).await
        })?;
        Ok(Self { pool })
    }

    fn write<T>(
        &self,
        work: impl AsyncFnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T, StoreError> {
        self.transaction(IsolationLevel::ReadCommitted, false, work)
    }

    /// All queries in `work` see the same snapshot.
    fn read<T>(
        &self,
        work: impl AsyncFnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T, StoreError> {
        self.transaction(IsolationLevel::RepeatableRead, true, work)
    }

    fn transaction<T>(
        &self,
        isolation: IsolationLevel,
        read_only: bool,
        work: impl AsyncFnOnce(&Transaction<'_>) -> Result<T>,
    ) -> Result<T, StoreError> {
        let call = async {
            let mut client = self.pool.get().await?;
            let transaction = client
                .build_transaction()
                .isolation_level(isolation)
                .read_only(read_only)
                .start()
                .await?;
            let result = work(&transaction).await?;
            transaction.commit().await?;
            Ok(result)
        };
        RUNTIME
            .block_on(async { timeout(CALL_TIMEOUT, call).await })
            .unwrap_or(Err(Failure::Timeout))
            .map_err(StoreError::new)
    }
}

impl HouseholdStore for PostgresStore {
    fn people(&self) -> Result<Vec<Person>, StoreError> {
        self.read(async |client| people::all(client).await)
    }

    fn add_person(&self, person: &Person) -> Result<PersonAdded, StoreError> {
        self.write(async |client| people::add(client, person).await)
    }

    fn records(&self) -> Result<Records, StoreError> {
        self.read(async |client| {
            Ok(Records {
                people: people::all(client).await?,
                expenses: expenses::all(client).await?,
            })
        })
    }

    fn add_expense(&self, expense: &Expense) -> Result<Option<Expense>, StoreError> {
        self.write(async |client| expenses::add(client, expense).await)
    }

    fn remove_expense(&self, id: ExpenseId) -> Result<bool, StoreError> {
        self.write(async |client| expenses::remove(client, id).await)
    }
}
