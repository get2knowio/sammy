//! The provider depends on the core alone, starts one program in one file, and chooses code by
//! target only where it says it does (spec 007, scenario-matrix.md §10: D11, D12).

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every source file under `src/`, as a path relative to it with `/` separators.
fn sources() -> Vec<(String, String)> {
    let base = root().join("src");
    let mut directories = vec![base.clone()];
    let mut found = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).expect("src is readable") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let name = path
                .strip_prefix(&base)
                .expect("below src")
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            found.push((name, read(&path)));
        }
    }
    assert!(found.len() >= 8, "too few source files were read");
    found
}

fn source(name: &str) -> String {
    read(&root().join("src").join(name))
}

/// The part of a file before its test module.
fn outside_tests(text: &str) -> &str {
    text.split("#[cfg(test)]\nmod tests").next().unwrap_or(text)
}

#[test]
fn d11_the_manifest_lists_the_core_alone() {
    let manifest = read(&root().join("Cargo.toml"));
    let lines: Vec<&str> = manifest
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let start = lines
        .iter()
        .position(|line| *line == "[dependencies]")
        .expect("a [dependencies] table");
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
        assert!(!line.starts_with("[target"), "a target table");
    }
    assert!(!root().join("build.rs").exists(), "a build script");
}

#[test]
fn d12_one_process_start_in_one_file() {
    let starts: Vec<(String, usize)> = sources()
        .into_iter()
        .map(|(name, text)| (name, text.matches("Command::new").count()))
        .filter(|(_, count)| *count > 0)
        .collect();
    assert_eq!(starts, [("transport/runner.rs".to_owned(), 1)]);
}

#[test]
fn d12_the_script_runner_is_named_in_one_file() {
    let naming: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("osascript"))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(naming, ["transport/system.rs"]);
    let system = source("transport/system.rs");
    let product = outside_tests(&system);
    assert_eq!(product.matches("osascript").count(), 1);
    assert!(product.contains(r#"const PROGRAM: &str = "/usr/bin/osascript";"#));
    // Compiled only on macOS, so held here as text on every platform. The product's one entry
    // runs the fixed script's text, and nothing chosen by its caller.
    assert!(product.contains("execute(&script.text(), target, DEADLINE)"));
    assert_eq!(product.matches("pub").count(), 1, "one entry");
}

#[test]
fn d12_code_is_chosen_by_target_in_two_files() {
    for (name, text) in sources() {
        if name == "lib.rs" || name == "transport/mod.rs" {
            continue;
        }
        // A unit-test module is not a platform choice.
        let text = text.replace("#[cfg(test)]", "");
        for forbidden in ["cfg(", "cfg!", "cfg_attr"] {
            assert!(!text.contains(forbidden), "{name} has {forbidden}");
        }
    }
    let lib = source("lib.rs");
    assert!(lib.contains("pub const SUPPORTED: bool = true;"));
    assert!(lib.contains("pub const SUPPORTED: bool = false;"));
    let transport = source("transport/mod.rs");
    for gate in [
        "#[cfg(any(target_os = \"macos\", all(unix, test)))]\nmod runner;",
        "#[cfg(target_os = \"macos\")]\nmod system;",
    ] {
        assert!(transport.contains(gate), "transport/mod.rs lacks {gate}");
    }
}

#[test]
fn d12_no_unsafe_library_file_network_or_environment() {
    for (name, text) in sources() {
        for forbidden in ["unsafe", "serde", "std::env", "std::fs", "std::net"] {
            assert!(!text.contains(forbidden), "{name} names {forbidden}");
        }
    }
}
