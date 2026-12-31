//! File access with the path in each error.

use std::fs;
use std::path::{Path, PathBuf};

/// Generated folders.
const IGNORED: [&str; 5] = [
    "dist",
    "node_modules",
    "playwright-report",
    "target",
    "test-results",
];

pub(crate) fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| context(path, &error))
}

/// Every file under `folder` that matches, sorted. Skips hidden and generated folders.
pub(crate) fn find(folder: &Path, matches: impl Fn(&Path) -> bool) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).map_err(|error| context(&folder, &error))? {
            let entry = entry.map_err(|error| context(&folder, &error))?;
            let kind = entry
                .file_type()
                .map_err(|error| context(&entry.path(), &error))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if kind.is_dir() {
                if !name.starts_with('.') && !IGNORED.contains(&name.as_str()) {
                    folders.push(entry.path());
                }
            } else if matches(&entry.path()) {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

fn context(path: &Path, error: &std::io::Error) -> String {
    format!("{}: {error}", path.display())
}
