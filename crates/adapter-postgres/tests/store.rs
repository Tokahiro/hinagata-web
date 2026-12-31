//! Needs a PostgreSQL server: `TEST_DATABASE_URL` is the URL of a database in which the tests
//! can create schemas. Each test has a schema of its own.

mod support;

use std::process;
use std::sync::Barrier;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use adapter_memory::contract::{self, expense, person};
use adapter_postgres::{MAX_CONNECTIONS, OpenError, PostgresStore};
use application::{HouseholdStore, PersonAdded};
use support::{Proxy, execute, query_text};

fn server() -> String {
    std::env::var("TEST_DATABASE_URL").expect("TEST_DATABASE_URL: the URL of a test database")
}

/// The URL of a new, empty schema.
fn empty() -> String {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let server = server();
    let schema = format!(
        "test_{}_{}",
        process::id(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    );
    execute(&server, &format!("CREATE SCHEMA {schema}"));
    let separator = if server.contains('?') { '&' } else { '?' };
    format!("{server}{separator}options=-csearch_path%3D{schema}&application_name={schema}")
}

#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn the_store_meets_the_contract() {
    contract::check(|| PostgresStore::open(&empty()).unwrap());
}

#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn a_database_of_a_newer_version_is_rejected() {
    let url = empty();
    drop(PostgresStore::open(&url).unwrap());
    execute(&url, "INSERT INTO migration (version) VALUES (99)");
    let refused = PostgresStore::open(&url).err().unwrap();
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
}

#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn servers_can_start_at_the_same_time() {
    const SERVERS: u128 = 6;
    const EACH: u128 = 10;
    let url = empty();
    let together = Barrier::new(usize::try_from(SERVERS).unwrap());
    thread::scope(|scope| {
        for server in 1..=SERVERS {
            let (url, together) = (&url, &together);
            scope.spawn(move || {
                together.wait();
                let store = PostgresStore::open(url).unwrap();
                store
                    .add_person(&person(server, &format!("P{server}")))
                    .unwrap();
                together.wait();
                for number in 0..EACH {
                    let expense = expense(server * EACH + number, 0, &[server]);
                    assert_eq!(store.add_expense(&expense).unwrap(), None);
                }
            });
        }
    });
    let records = PostgresStore::open(&url).unwrap().records().unwrap();
    assert_eq!(records.people.len(), usize::try_from(SERVERS).unwrap());
    assert_eq!(
        records.expenses.len(),
        usize::try_from(SERVERS * EACH).unwrap()
    );
}

/// Two servers add the same name, and send the same expense while a third removes it.
#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn concurrent_calls_do_not_fail() {
    let url = empty();
    let stores = [(); 3].map(|()| PostgresStore::open(&url).unwrap());
    stores[0].add_person(&person(1, "Anna")).unwrap();
    let together = Barrier::new(3);
    thread::scope(|scope| {
        for (number, store) in (1..).zip(&stores) {
            let together = &together;
            scope.spawn(move || {
                for round in 0..100 {
                    together.wait();
                    let new = person(round * 10 + number + 100, &format!("Round {round}"));
                    let added = store.add_person(&new).unwrap();
                    assert!(!matches!(added, PersonAdded::IdTaken(_)));
                    if number == 3 {
                        store.remove_expense(expense(1, 0, &[1]).id()).unwrap();
                    } else {
                        store.add_expense(&expense(1, 0, &[1])).unwrap();
                    }
                }
            });
        }
    });
    // Anna and one person of each round.
    assert_eq!(stores[0].people().unwrap().len(), 101);
}

/// Runs one call on each connection of the pool at the same time.
fn use_every_connection(store: &PostgresStore) {
    let start = Barrier::new(MAX_CONNECTIONS);
    thread::scope(|scope| {
        for _ in 0..MAX_CONNECTIONS {
            scope.spawn(|| {
                start.wait();
                store.people().unwrap();
            });
        }
    });
}

#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn frozen_connections_are_replaced() {
    let proxy = Proxy::new(&empty());
    let store = PostgresStore::open(&proxy.url).unwrap();
    store.add_person(&person(1, "Anna")).unwrap();
    use_every_connection(&store);
    proxy.freeze();
    let start = Instant::now();
    assert_eq!(store.people().unwrap().len(), 1);
    assert!(start.elapsed() < Duration::from_secs(6), "{start:?}");
}

#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn closed_connections_are_replaced() {
    let url = empty();
    let store = PostgresStore::open(&url).unwrap();
    use_every_connection(&store);
    execute(
        &server(),
        &format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
             WHERE application_name = '{}'",
            url.rsplit('=').next().unwrap()
        ),
    );
    use_every_connection(&store);
}

/// The database does not notice that a client gave up. Without a statement timeout, each call would
/// leave a waiting process there.
#[test]
#[ignore = "needs TEST_DATABASE_URL"]
fn a_call_that_waits_for_a_lock_is_cancelled_in_the_database() {
    let url = empty();
    let store = PostgresStore::open(&url).unwrap();
    let count = |waits_for: &str| {
        let name = url.rsplit('=').next().unwrap();
        query_text(
            &server(),
            &format!(
                "SELECT count(*) FROM pg_stat_activity
                 WHERE application_name = '{name}' AND wait_event_type = '{waits_for}'"
            ),
        )
    };
    let locker = url.clone();
    thread::spawn(move || {
        let lock = "BEGIN; LOCK TABLE person IN ACCESS EXCLUSIVE MODE; SELECT pg_sleep(60)::text";
        query_text(&locker, lock);
    });
    while count("Timeout") == "0" {
        thread::sleep(Duration::from_millis(50));
    }
    thread::scope(|scope| {
        for _ in 0..MAX_CONNECTIONS {
            scope.spawn(|| store.people().unwrap_err());
        }
    });
    assert_eq!(count("Lock"), "0");
}

#[test]
fn an_invalid_url_does_not_show_the_password() {
    let refused = PostgresStore::open("postgres://anna:secret@db:port/app")
        .err()
        .unwrap();
    assert!(!format!("{refused} {refused:?}").contains("secret"));
}
