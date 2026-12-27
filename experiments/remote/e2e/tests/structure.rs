//! RS03, RS05, RS10 and RS11 (contracts/scenario-matrix.md §10): read from the sources.

use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("e2e is in the workspace")
        .to_owned()
}

fn read(path: impl AsRef<Path>) -> String {
    let path = workspace().join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{path:?}"))
}

/// The files of a crate's `src`, without their unit tests and comment lines.
fn sources(name: &str) -> Vec<(String, String)> {
    let directory = workspace().join(name).join("src");
    let mut found: Vec<(String, String)> = std::fs::read_dir(&directory)
        .expect("a source directory")
        .map(|entry| {
            let path = entry.expect("an entry").path();
            let text = std::fs::read_to_string(&path).expect("a source file");
            let text = text.replace("\r\n", "\n");
            let code = text.split("#[cfg(test)]").next().unwrap_or_default();
            let code = code
                .lines()
                .filter(|line| !line.trim_start().starts_with("//"))
                .collect::<Vec<_>>()
                .join("\n");
            let file = path.file_name().expect("a name").to_string_lossy().into();
            (file, code)
        })
        .collect();
    found.sort();
    assert!(!found.is_empty());
    found
}

const PRODUCT: [&str; 3] = ["link", "gateway", "device"];

#[test]
fn rs03_no_unsafe_code() {
    assert!(read("Cargo.toml").contains("unsafe_code = \"forbid\""));
    for name in PRODUCT {
        assert!(read(format!("{name}/Cargo.toml")).contains("[lints]\nworkspace = true"));
        for (file, code) in sources(name) {
            assert!(!code.contains("unsafe"), "{name}/{file}");
        }
    }
}

#[test]
fn rs05_the_connector_starts_one_program_and_has_no_owner_side() {
    let mut spawns = 0;
    for (file, code) in sources("device") {
        let here = code.matches("Command::new(").count();
        if here > 0 {
            assert_eq!(file, "bridge.rs");
            assert!(code.contains(".arg(\"bridge\")\n        .arg(\"--endpoint\")"));
            assert_eq!(code.matches(".arg(").count(), 3);
        }
        spawns += here;
        for absent in [
            "--control",
            "hello 1",
            ".key\"",
            "approve",
            "revoke",
            "reload",
        ] {
            assert!(!code.contains(absent), "{file}: {absent}");
        }
        for listener in ["TcpListener", "UnixListener", "UdpSocket", ".bind("] {
            assert!(!code.contains(listener), "{file}: {listener}");
        }
    }
    assert_eq!(spawns, 1);
}

#[test]
fn rs10_platform_conditions_are_at_the_top_of_each_crate() {
    for name in PRODUCT {
        for (file, code) in sources(name) {
            if file != "main.rs" && file != "lib.rs" {
                assert!(
                    !code.contains("cfg(") && !code.contains("cfg!("),
                    "{name}/{file}"
                );
            }
        }
    }
}

#[test]
fn rs11_two_programs_that_share_the_protocol_alone_and_read_no_environment() {
    for (name, other) in [("gateway", "device"), ("device", "gateway")] {
        let manifest = read(format!("{name}/Cargo.toml"));
        assert!(manifest.contains("sammy-remote-link"));
        assert!(!manifest.contains(&format!("sammy-remote-{other}")));
        for (file, code) in sources(name) {
            for read in [
                "env::var",
                "var_os",
                "env::vars",
                "home_dir",
                "XDG_",
                "\"HOME\"",
            ] {
                assert!(!code.contains(read), "{name}/{file}: {read}");
            }
        }
    }
}
