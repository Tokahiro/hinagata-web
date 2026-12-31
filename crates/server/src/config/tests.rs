use super::*;

fn read(variables: &[(&str, &str)]) -> Result<Config, ConfigError> {
    Config::read(|name| {
        variables
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| OsString::from(value))
    })
}

#[test]
fn the_server_listens_on_localhost_by_default() {
    for variables in [&[][..], &[("HOST", ""), ("PORT", ""), ("WEB_DIR", "")]] {
        let config = read(variables).unwrap();
        assert_eq!(config.address.to_string(), "127.0.0.1:3000");
        assert_eq!(config.web_dir, None);
    }
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("index.html"), "").unwrap();
    let web_dir = folder.path().to_str().unwrap();
    let config = read(&[("HOST", "::"), ("PORT", "8080"), ("WEB_DIR", web_dir)]).unwrap();
    assert_eq!(config.address.to_string(), "[::]:8080");
    assert_eq!(config.web_dir.as_deref(), Some(folder.path()));
}

#[test]
fn an_invalid_value_is_an_error_that_names_the_variable() {
    let folder = tempfile::tempdir().unwrap();
    let empty = folder.path().to_str().unwrap();
    for (name, value) in [("HOST", "home"), ("PORT", "65536"), ("WEB_DIR", empty)] {
        let refused = read(&[(name, value)]).unwrap_err().to_string();
        assert!(refused.starts_with(name), "{refused}");
        assert!(refused.contains(value), "{refused}");
    }
}
