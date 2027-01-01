//! The core depends on nothing but the standard library, and performs no input or output
//! (spec 004, FR-006 and FR-007).

use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 24] = [
    "rmcp",
    "tokio",
    "serde",
    "schemars",
    "libc",
    "windows",
    "std::fs",
    "std::env",
    "std::net",
    "std::process",
    "std::time",
    "std::thread",
    "std::os",
    "std::io",
    // A grouped or renamed import could hide any of the above.
    "std::{",
    "use std;",
    "use std as",
    "unsafe",
    "cfg(target_os",
    "cfg(unix",
    "cfg(windows",
    "include",
    "extern ",
    "#[path",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

fn sources(directory: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_dir() {
            sources(&path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

#[test]
fn the_manifest_lists_no_dependency() -> Result<(), String> {
    let manifest = read(&root().join("Cargo.toml"))?;
    let lines: Vec<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let start = lines
        .iter()
        .position(|line| *line == "[dependencies]")
        .ok_or("no [dependencies] table")?;
    let entries: Vec<&&str> = lines
        .iter()
        .skip(start + 1)
        .take_while(|line| !line.starts_with('['))
        .collect();
    assert!(entries.is_empty(), "the core gained a dependency");
    for line in &lines {
        for table in ["[dependencies.", "dev-dependencies", "build-dependencies"] {
            assert!(!line.contains(table), "the core's manifest has {table}");
        }
        assert!(
            !line.starts_with("[target"),
            "the core's manifest has a target table"
        );
    }
    Ok(())
}

#[test]
fn the_sources_name_no_library_and_do_no_io() -> Result<(), String> {
    let mut files = Vec::new();
    sources(&root().join("src"), &mut files)?;
    assert!(!files.is_empty());
    for file in files {
        let text = read(&file)?;
        for name in FORBIDDEN {
            assert!(!text.contains(name), "{} names {name}", file.display());
        }
    }
    Ok(())
}

const PANICKING: [&str; 5] = [".unwrap()", ".expect(", "panic!", "todo!", "unimplemented!"];

/// Outside its tests the core has no way to panic on purpose. In each file the unit tests are
/// the last item, so everything from `#[cfg(test)]` on is test code.
#[test]
fn the_sources_do_not_panic_outside_tests() -> Result<(), String> {
    let mut files = Vec::new();
    sources(&root().join("src"), &mut files)?;
    for file in files {
        let text = read(&file)?;
        let product = text.split("#[cfg(test)]").next().unwrap_or_default();
        for name in PANICKING {
            assert!(!product.contains(name), "{} has {name}", file.display());
        }
    }
    Ok(())
}

/// The sealed values are private to `engine.rs`, and privacy reaches child modules: one declared
/// there could construct them.
#[test]
fn the_engine_declares_no_child_module() -> Result<(), String> {
    let engine = read(&root().join("src/engine.rs"))?;
    let declares = |line: &str| {
        let line = line.trim_start();
        !line.starts_with("//") && (line.starts_with("mod ") || line.contains(" mod "))
    };
    assert!(!engine.lines().any(declares), "engine.rs declares a module");
    assert!(
        !root().join("src/engine").exists(),
        "engine has a directory"
    );
    Ok(())
}

/// The owner scope is what a later resource reuses (spec 015, FR-060): it is written without
/// reference to any one resource or application.
#[test]
fn the_owner_scope_names_nothing_about_a_resource() -> Result<(), String> {
    const WORDS: [&str; 9] = [
        "mail", "mailbox", "flag", "colour", "color", "folder", "apple", "outlook", "imap",
    ];
    let text = read(&root().join("src/scope.rs"))?.to_lowercase();
    for word in WORDS {
        assert!(!text.contains(word), "scope.rs names {word}");
    }
    Ok(())
}
