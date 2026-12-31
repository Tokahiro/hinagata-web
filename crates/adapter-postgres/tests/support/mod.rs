use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use tokio::runtime::Builder;
use tokio_postgres::config::Host;
use tokio_postgres::{Config, NoTls, SimpleQueryMessage};

/// A TCP proxy that can drop packets like a firewall that has forgotten a connection.
pub struct Proxy {
    /// The URL of the database through this proxy.
    pub url: String,
    opened: Arc<AtomicUsize>,
    /// Connections with a number below this one forward nothing.
    frozen: Arc<AtomicUsize>,
}

impl Proxy {
    pub fn new(url: &str) -> Self {
        let config: Config = url.parse().unwrap();
        let [Host::Tcp(host)] = config.get_hosts() else {
            panic!("TEST_DATABASE_URL must have one TCP host");
        };
        let database = (
            host.clone(),
            config.get_ports().first().copied().unwrap_or(5432),
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let proxy = Self {
            url: format!(
                "host=127.0.0.1 port={} user='{}' password='{}' dbname='{}' options='{}'",
                listener.local_addr().unwrap().port(),
                config.get_user().unwrap(),
                String::from_utf8_lossy(config.get_password().unwrap_or_default()),
                config.get_dbname().unwrap(),
                config.get_options().unwrap(),
            ),
            opened: Arc::default(),
            frozen: Arc::default(),
        };
        let (opened, frozen) = (Arc::clone(&proxy.opened), Arc::clone(&proxy.frozen));
        thread::spawn(move || {
            for client in listener.incoming().map(Result::unwrap) {
                let server = TcpStream::connect(&database).unwrap();
                let number = opened.fetch_add(1, Ordering::SeqCst);
                for (from, to) in [
                    (client.try_clone().unwrap(), server.try_clone().unwrap()),
                    (server, client),
                ] {
                    let frozen = Arc::clone(&frozen);
                    thread::spawn(move || {
                        forward(from, to, || number < frozen.load(Ordering::SeqCst));
                    });
                }
            }
        });
        proxy
    }

    /// Freezes the open connections. New ones work.
    pub fn freeze(&self) {
        self.frozen
            .store(self.opened.load(Ordering::SeqCst), Ordering::SeqCst);
    }
}

fn forward(mut from: TcpStream, mut to: TcpStream, is_frozen: impl Fn() -> bool) {
    let mut buffer = [0; 8192];
    while let Ok(count @ 1..) = from.read(&mut buffer) {
        if !is_frozen() && to.write_all(&buffer[..count]).is_err() {
            break;
        }
    }
}

/// Runs `sql` on the database at `url`.
pub fn execute(url: &str, sql: &str) {
    query_text(url, &format!("{sql}; SELECT 0::text"));
}

/// The first value that `sql` returns.
pub fn query_text(url: &str, sql: &str) -> String {
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    runtime.block_on(async {
        let (client, connection) = tokio_postgres::connect(url, NoTls).await.unwrap();
        tokio::spawn(connection);
        let found = client.simple_query(sql).await.unwrap();
        let first = found.iter().find_map(|message| match message {
            SimpleQueryMessage::Row(row) => row.get(0).map(str::to_string),
            _ => None,
        });
        first.unwrap()
    })
}
