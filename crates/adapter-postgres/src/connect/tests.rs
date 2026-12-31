use tokio_postgres::config::SslMode;

use super::config;

#[test]
fn tls_is_required_unless_the_database_is_local() {
    for (host, mode) in [
        ("db.example/app", SslMode::Require),
        ("localhost,db.example/app", SslMode::Require),
        ("localhost/app", SslMode::Disable),
        ("127.0.0.1/app", SslMode::Disable),
        ("[::1]/app", SslMode::Disable),
        // The driver connects to `hostaddr`, whatever the name is.
        ("localhost/app?hostaddr=192.0.2.2", SslMode::Require),
        ("db.example/app?hostaddr=127.0.0.1", SslMode::Disable),
        (
            "localhost,localhost/app?hostaddr=127.0.0.1,192.0.2.2",
            SslMode::Require,
        ),
        // An explicit sslmode wins.
        ("localhost/app?sslmode=require", SslMode::Require),
        ("db.example/app?sslmode=disable", SslMode::Disable),
    ] {
        let config = config(&format!("postgres://a:b@{host}")).unwrap();
        assert_eq!(config.get_ssl_mode(), mode, "{host}");
    }
}

#[test]
fn the_url_can_override_the_tcp_timeouts() {
    let seconds = |url: &str| {
        let config = config(url).unwrap();
        [
            config.get_tcp_user_timeout().copied(),
            Some(config.get_keepalives_idle()),
            config.get_keepalives_interval(),
        ]
        .map(|timeout| timeout.unwrap().as_secs())
    };
    assert_eq!(seconds("postgres://a@db/app"), [10, 10, 5]);
    let overrides = "tcp_user_timeout=20000&keepalives_idle=60&keepalives_interval=30";
    assert_eq!(
        seconds(&format!("postgres://a@db/app?{overrides}")),
        [20, 60, 30]
    );
}
