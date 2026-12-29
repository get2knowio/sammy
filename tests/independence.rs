//! What the build does not enforce about the root package (spec 005, contracts/
//! scenario-matrix.md §6, D3): its dependencies, and what each part of `src/` may name.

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
    assert!(found.len() > 5, "too few source files were read");
    found
}

#[test]
fn the_root_package_has_seven_dependencies_and_no_other_table() {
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
    let names: Vec<&str> = lines
        .iter()
        .skip(start + 1)
        .take_while(|line| !line.starts_with('['))
        .map(|line| line.split([' ', '=']).next().unwrap_or_default())
        .collect();
    assert_eq!(
        names,
        [
            "sammy-core",
            "sammy-mail-memory",
            "sammy-mail-apple",
            "sammy-mail-outlook",
            "serde",
            "serde_json",
            "sha2"
        ]
    );
    for line in &lines {
        for table in ["[dependencies.", "dev-dependencies", "build-dependencies"] {
            assert!(!line.contains(table), "the manifest has {table}");
        }
        assert!(!line.starts_with("[target"), "a target table");
    }
}

#[test]
fn the_sources_name_no_runtime_network_process_or_environment() {
    for (name, text) in sources() {
        for forbidden in [
            "rmcp",
            "tokio",
            // Without the path before them, so that no form of `use` hides one.
            "env::var",
            "Command::new",
            "process::Command",
            "process::{",
            "Tcp",
            "Udp",
            "unsafe",
        ] {
            assert!(!text.contains(forbidden), "{name} names {forbidden}");
        }
    }
}

#[test]
fn platform_code_is_chosen_in_one_file() {
    for (name, text) in sources() {
        // A unit-test module is not a platform choice.
        let text = text.replace("#[cfg(test)]", "");
        if name == "endpoint/mod.rs" {
            continue;
        }
        for forbidden in ["cfg(", "cfg!", "cfg_attr"] {
            assert!(!text.contains(forbidden), "{name} has {forbidden}");
        }
    }
}

/// Spec 012, FR-075: a caller is declared verified in two places and no third, one for each
/// endpoint. A line that is only a comment declares nothing.
#[test]
fn only_the_endpoint_declares_a_caller_verified() {
    for origin in ["local_endpoint", "remote_endpoint"] {
        let found: Vec<String> = sources()
            .iter()
            .flat_map(|(name, text)| {
                text.lines()
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .flat_map(|line| line.match_indices(origin).map(|_| name.clone()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(found, ["endpoint/mod.rs"], "{origin}");
    }
}

#[test]
fn the_bridge_names_nothing_that_could_decide() {
    for (name, text) in sources() {
        if name != "bridge.rs" {
            continue;
        }
        for forbidden in [
            "serde",
            "sammy_core",
            "sammy_mail_memory",
            "crate::mcp",
            "crate::service",
            "crate::policy_file",
            "crate::store_file",
            "process::",
        ] {
            assert!(!text.contains(forbidden), "bridge.rs names {forbidden}");
        }
    }
}

/// The names by which the owner's side can be reached.
const OWNER_SIDE: [&str; 5] = [
    "OwnerPort",
    "owner_port",
    "crate::control",
    "crate::owner",
    "crate::approvals",
];

/// D6 of spec 006: nothing that reads what a client sends can name the owner's side.
#[test]
fn the_mcp_layer_cannot_answer_for_the_owner() {
    let mut read = 0;
    for (name, text) in sources() {
        if name.starts_with("mcp/") {
            read += 1;
            for forbidden in OWNER_SIDE {
                assert!(!text.contains(forbidden), "{name} names {forbidden}");
            }
        }
    }
    assert!(read >= 4, "too few files of the MCP layer were read");
}

/// D7: nor can the bridge, which a client starts.
#[test]
fn the_bridge_is_not_an_owner() {
    for (name, text) in sources() {
        if name != "bridge.rs" {
            continue;
        }
        for forbidden in OWNER_SIDE.into_iter().chain(["audit"]) {
            assert!(!text.contains(forbidden), "bridge.rs names {forbidden}");
        }
    }
}

/// D8: the terminal is checked in one place, and the owner's loop, which checks nothing, is
/// started from there alone.
#[test]
fn the_terminal_check_is_in_main() {
    let naming = |what: &str| -> Vec<String> {
        sources()
            .into_iter()
            .filter(|(_, text)| text.contains(what))
            .map(|(name, _)| name)
            .collect()
    };
    assert_eq!(naming("IsTerminal"), ["main.rs"]);
    assert_eq!(naming("owner::run("), ["main.rs"]);
}

/// D9: what belongs to one operating system, and the key file's name, stay in the endpoint.
#[test]
fn the_platform_and_the_key_file_stay_in_the_endpoint() {
    for (name, text) in sources() {
        if name.starts_with("endpoint/") {
            continue;
        }
        for forbidden in ["std::os", "urandom", "\".key\""] {
            assert!(!text.contains(forbidden), "{name} names {forbidden}");
        }
    }
}

/// D13 of spec 007: the Apple Mail crate is named where the provider is chosen and nowhere
/// else under `src/`.
#[test]
fn the_apple_provider_is_named_where_it_is_chosen() {
    let naming: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("sammy_mail_apple"))
        .map(|(name, _)| name)
        .collect();
    assert!(!naming.is_empty(), "nothing names the provider");
    for name in naming {
        assert!(
            name == "provider.rs" || name == "main.rs",
            "{name} names sammy_mail_apple"
        );
    }
}

/// D18 of spec 008: so is the classic Outlook crate.
#[test]
fn the_outlook_provider_is_named_where_it_is_chosen() {
    let naming: Vec<String> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains("sammy_mail_outlook"))
        .map(|(name, _)| name)
        .collect();
    assert!(!naming.is_empty(), "nothing names the provider");
    for name in naming {
        assert!(
            name == "provider.rs" || name == "main.rs",
            "{name} names sammy_mail_outlook"
        );
    }
}

/// D20 of spec 008: the workspace's product sources start a program in exactly two places, one
/// in the bounded runner of each native provider.
#[test]
fn two_places_start_a_program_one_in_each_native_provider() {
    let mut starts = Vec::new();
    let mut directories = vec![root().join("src"), root().join("crates")];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).expect("readable") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                // A crate's integration tests are not product sources.
                if path.file_name().is_some_and(|name| name != "tests") {
                    directories.push(path);
                }
                continue;
            }
            if path.extension().is_some_and(|extension| extension == "rs") {
                let count = read(&path).matches("Command::new").count();
                if count > 0 {
                    let name = path
                        .strip_prefix(root())
                        .expect("below the root")
                        .components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect::<Vec<_>>()
                        .join("/");
                    starts.push((name, count));
                }
            }
        }
    }
    starts.sort();
    assert_eq!(
        starts,
        [
            (
                "crates/sammy-mail-apple/src/transport/runner.rs".to_owned(),
                1
            ),
            (
                "crates/sammy-mail-outlook/src/transport/runner.rs".to_owned(),
                1
            ),
        ]
    );
}
