//! CL03, CL04, CL05, HT01: what the workspace holds, and what the sources may name.

use std::path::{Path, PathBuf};

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("readable")
}

/// Every package of the lock: what the program is built from, and what only its tests are (the
/// SDK's client and its HTTP library). A package that arrives is a change to this list.
const LOCKED: &str = include_str!("locked-packages.txt");

#[test]
fn cl03_the_lock_holds_these_packages_and_no_other() {
    let lock = read(&here().join("Cargo.lock"));
    let mut names: Vec<&str> = lock
        .lines()
        .filter_map(|line| line.strip_prefix("name = \""))
        .filter_map(|name| name.strip_suffix('"'))
        .collect();
    names.sort_unstable();
    assert_eq!(names, LOCKED.lines().collect::<Vec<_>>());
}

fn version(manifest: &Path) -> String {
    read(manifest)
        .lines()
        .find_map(|line| line.strip_prefix("version = \""))
        .and_then(|rest| rest.split('"').next())
        .expect("a version")
        .to_owned()
}

#[test]
fn cl04_the_version_is_the_roots() {
    assert_eq!(
        version(&here().join("Cargo.toml")),
        version(&here().join("../Cargo.toml"))
    );
}

/// The sources, each with its name.
fn sources() -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = std::fs::read_dir(here().join("src"))
        .expect("readable")
        .map(|entry| entry.expect("an entry").path())
        .map(|path| {
            let name = path
                .file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned();
            (name, read(&path))
        })
        .collect();
    found.sort();
    assert!(found.len() > 5);
    found
}

#[test]
fn cl05_the_platform_is_chosen_in_one_file() {
    for (name, text) in sources() {
        let chooses = [
            "cfg(unix",
            "cfg(windows",
            "cfg(not(unix",
            "cfg(not(windows",
            "target_os",
            "target_family",
        ]
        .iter()
        .any(|word| text.contains(word));
        assert_eq!(chooses, name == "main.rs", "{name}");
    }
}

/// HT01: the program declares no caller. Only the service's two endpoints do.
#[test]
fn ht01_the_program_declares_no_caller() {
    for (name, text) in sources() {
        for word in ["remote_endpoint", "local_endpoint", "VerifiedCaller"] {
            assert!(!text.contains(word), "{name}: {word}");
        }
    }
}
