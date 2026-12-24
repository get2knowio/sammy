//! The provider depends on the core alone, and reads no file, opens nothing and names no
//! protocol (spec 005, FR-032).

use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 12] = [
    "serde",
    "rmcp",
    "tokio",
    "mcp",
    "std::fs",
    "std::net",
    "std::process",
    "std::env",
    "unsafe",
    "cfg(target_os",
    "cfg(unix",
    "cfg(windows",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

#[test]
fn the_manifest_lists_the_core_alone() -> Result<(), String> {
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
    let entries: Vec<&str> = lines
        .iter()
        .skip(start + 1)
        .take_while(|line| !line.starts_with('['))
        .copied()
        .collect();
    assert_eq!(entries, [r#"sammy-core = { path = "../sammy-core" }"#]);
    for line in &lines {
        for table in ["[dependencies.", "dev-dependencies", "build-dependencies"] {
            assert!(!line.contains(table), "the manifest has {table}");
        }
        assert!(
            !line.starts_with("[target"),
            "the manifest has a target table"
        );
    }
    Ok(())
}

#[test]
fn the_sources_name_no_library_and_do_no_io() -> Result<(), String> {
    let mut directories = vec![root().join("src")];
    let mut files = 0;
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).map_err(|error| error.to_string())? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            files += 1;
            let text = read(&path)?;
            for name in FORBIDDEN {
                assert!(!text.contains(name), "{} names {name}", path.display());
            }
        }
    }
    assert!(files >= 1, "no source file was read");
    Ok(())
}
