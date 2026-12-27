//! The programs under test, built once per test binary. Stable Cargo gives a test no binary of
//! another package, so it asks Cargo for them.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The programs.
pub struct Programs {
    /// The product.
    pub sammy: PathBuf,
    /// The prototype's gateway.
    pub gateway: PathBuf,
    /// The prototype's device connector.
    pub device: PathBuf,
}

/// The root of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("e2e is three levels below the root")
        .to_owned()
}

fn cargo_build(manifest: &Path, target: &Path, what: &[&str]) {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--locked", "--quiet", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(target)
        .args(what)
        .status()
        .expect("cargo runs");
    assert!(status.success(), "cargo build of {manifest:?} failed");
}

/// Builds them if this process has not yet.
pub fn programs() -> &'static Programs {
    static PROGRAMS: OnceLock<Programs> = OnceLock::new();
    PROGRAMS.get_or_init(|| {
        // Cargo marks its target directory. The layout below it differs between versions.
        let test = std::env::current_exe().expect("the test's own path");
        let target = test
            .ancestors()
            .find(|path| path.join("CACHEDIR.TAG").is_file())
            .expect("the test runs inside a target directory");
        let exe = std::env::consts::EXE_SUFFIX;
        let root = root();
        let product = target.join("sammy-root");
        cargo_build(&root.join("Cargo.toml"), &product, &["--bin", "sammy"]);
        cargo_build(
            &root.join("experiments/remote/Cargo.toml"),
            target,
            &["--workspace", "--bins"],
        );
        Programs {
            sammy: product.join("debug").join(format!("sammy{exe}")),
            gateway: target
                .join("debug")
                .join(format!("sammy-remote-gateway{exe}")),
            device: target
                .join("debug")
                .join(format!("sammy-remote-device{exe}")),
        }
    })
}
