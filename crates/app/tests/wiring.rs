use std::ffi::OsString;
use std::path::{Path, PathBuf};

use app::{Config, ConfigError, OpenError, Place, open};
use domain::{Currency, Invalid, PersonId, Uuid};

fn read(variables: &[(&str, &str)], home: Option<&str>) -> Result<Config, ConfigError> {
    let find = |name: &str| {
        variables
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| OsString::from(value))
    };
    Config::read(find, home.map(PathBuf::from))
}

fn in_folder(folder: &Path) -> Config {
    Config {
        place: Place::Folder(folder.to_path_buf()),
        currency: Currency::default(),
    }
}

#[test]
fn variables_override_the_defaults() {
    let config = read(&[("DATA_DIR", "/data"), ("CURRENCY", "")], None).unwrap();
    assert_eq!(config.place, Place::Folder("/data".into()));
    assert_eq!(config.currency.code(), "EUR");
    let config = read(&[("DATA_DIR", "/data"), ("CURRENCY", "CHF")], None).unwrap();
    assert_eq!(config.currency.code(), "CHF");
}

#[cfg(not(windows))]
#[test]
fn the_default_folder_follows_the_xdg_specification() {
    let home = Some("/home/anna");
    for (xdg, folder) in [
        ("", "/home/anna/.local/share/expenses"),
        ("relative", "/home/anna/.local/share/expenses"),
        ("/xdg", "/xdg/expenses"),
    ] {
        let config = read(&[("XDG_DATA_HOME", xdg), ("DATA_DIR", "")], home).unwrap();
        assert_eq!(config.place, Place::Folder(folder.into()), "{xdg}");
    }
}

#[cfg(windows)]
#[test]
fn the_default_folder_is_in_local_app_data() {
    let local = r"C:\Users\anna\AppData\Local";
    let config = read(&[("LOCALAPPDATA", local), ("DATA_DIR", "")], None).unwrap();
    let folder = r"C:\Users\anna\AppData\Local\expenses".into();
    assert_eq!(config.place, Place::Folder(folder));
}

#[test]
fn a_database_url_overrides_the_folder_and_is_not_printed() {
    let url = "postgres://anna:secret@db/expenses";
    let config = read(&[("DATABASE_URL", url), ("DATA_DIR", "/data")], None).unwrap();
    assert_eq!(config.place, Place::Postgres(url.to_string()));
    assert!(!format!("{config:?}").contains("secret"));
    assert_eq!(
        read(&[("DATABASE_URL", "mysql://db/expenses")], None),
        Err(ConfigError::DatabaseUrl)
    );
}

#[test]
fn an_invalid_configuration_is_an_error() {
    assert_eq!(read(&[], None), Err(ConfigError::NoDataDir));
    assert_eq!(
        read(&[("DATA_DIR", "/data"), ("CURRENCY", "euro")], None),
        Err(ConfigError::Currency(Invalid::Currency))
    );
}

#[test]
fn the_data_folder_is_created_and_keeps_the_data() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("a/b");
    let config = in_folder(&data);
    open(&config)
        .unwrap()
        .add_person(PersonId(Uuid(1)), "Anna")
        .unwrap();
    assert_eq!(open(&config).unwrap().people().unwrap().len(), 1);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&data).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
    }
}

#[test]
fn the_error_names_a_folder_that_cannot_be_created() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("file");
    std::fs::write(&file, "").unwrap();
    let data = file.join("data");
    let refused = open(&in_folder(&data)).err().unwrap();
    assert!(matches!(refused, OpenError::Folder { .. }), "{refused}");
    let named = data.display().to_string();
    assert!(refused.to_string().contains(&named), "{refused}");
}
