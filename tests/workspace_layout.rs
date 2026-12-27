//! Guards the one way the workspace can rot: `ci.yml` and the documented commands run at the
//! root without `--workspace`, so a member that is not a default member is silently skipped.

use std::path::Path;

/// The quoted entries of the array assigned to `key` in the `[workspace]` table.
fn array(manifest: &str, key: &str) -> Result<Vec<String>, String> {
    let table = manifest
        .split_once("[workspace]")
        .ok_or("no [workspace] table")?
        .1;
    let table = table.split("\n[").next().unwrap_or(table);
    let prefix = format!("{key} = [");
    let line = table
        .lines()
        .find(|line| line.starts_with(&prefix))
        .ok_or(format!("no one-line `{key}` array in [workspace]"))?;
    let inside = line
        .strip_prefix(&prefix)
        .and_then(|rest| rest.trim_end().strip_suffix(']'))
        .ok_or(format!("`{key}` is not a one-line array"))?;
    Ok(inside
        .split(',')
        .map(|entry| entry.trim().trim_matches('"').to_owned())
        .filter(|entry| !entry.is_empty())
        .collect())
}

fn manifest() -> Result<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    std::fs::read_to_string(path).map_err(|error| error.to_string())
}

#[test]
fn every_member_is_a_default_member() -> Result<(), String> {
    let manifest = manifest()?;
    let members = array(&manifest, "members")?;
    assert_eq!(members, array(&manifest, "default-members")?);
    assert!(members.iter().any(|m| m == "."));
    assert!(members.iter().any(|m| m == "crates/sammy-core"));
    assert!(members.iter().any(|m| m == "crates/sammy-mail-memory"));
    assert!(members.iter().any(|m| m == "crates/sammy-mail-apple"));
    assert!(members.iter().any(|m| m == "crates/sammy-mail-outlook"));
    Ok(())
}

/// The toolchain CI checks is the one the manifest declares.
#[test]
fn ci_checks_the_declared_minimum_rust() -> Result<(), String> {
    let manifest = manifest()?;
    let declared = manifest
        .lines()
        .find_map(|line| line.strip_prefix("rust-version = "))
        .ok_or("no rust-version")?
        .trim_matches('"');
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/ci.yml");
    let ci = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let check = format!("cargo +{declared} check --workspace --all-targets --locked");
    assert!(ci.contains(&check), "ci.yml does not run `{check}`");
    Ok(())
}

#[test]
fn the_experiment_stays_outside_the_workspace() -> Result<(), String> {
    let manifest = manifest()?;
    let excluded = array(&manifest, "exclude")?;
    assert!(excluded.contains(&"experiments/mcp".to_owned()));
    assert!(excluded.contains(&"experiments/remote".to_owned()));
    Ok(())
}
