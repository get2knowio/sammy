//! The probe's independence from the server is a fact about its own files, checked here.

const MANIFEST: &str = include_str!("../Cargo.toml");

/// The non-blank, non-comment lines of one manifest table.
fn table(name: &str) -> Vec<&str> {
    MANIFEST
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != name)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect()
}

#[test]
fn the_probe_depends_on_serde_json_alone() {
    let tables: Vec<&str> = MANIFEST
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('[') && line.contains("dependencies"))
        .collect();
    assert_eq!(tables, ["[dependencies]"]);
    assert_eq!(table("[dependencies]"), [r#"serde_json = "1""#]);
}

#[test]
fn no_probe_source_names_the_server_sdk() -> Result<(), std::io::Error> {
    // Spelled in two parts so that this file may name what it looks for.
    let sdk = ["rm", "cp"].concat();
    let mut directories = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
    let mut files = 0;
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                directories.push(path);
            } else {
                files += 1;
                assert!(
                    !std::fs::read_to_string(&path)?
                        .to_lowercase()
                        .contains(&sdk),
                    "{} names the SDK",
                    path.display()
                );
            }
        }
    }
    assert!(files >= 5, "only {files} source files were read");
    Ok(())
}
