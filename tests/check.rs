use assert_cmd::Command;
use predicates::str::contains;
use std::fs;
use std::path::{Path, PathBuf};

/// A throwaway directory that is removed when the test finishes.
struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("cargo-readme-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("failed to create temporary directory");
        TempDir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PROJECT_ROOT: &str = "tests/project-with-version";

fn readme_command(project_root: &str) -> Command {
    let mut command = Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap();
    command.args(["readme", "--project-root", project_root]);
    command
}

#[test]
fn check_succeeds_when_readme_is_up_to_date() {
    let tmp = TempDir::new("check-up-to-date");
    let readme = tmp.path().join("README.md");

    readme_command(PROJECT_ROOT)
        .args(["-o", readme.to_str().unwrap()])
        .assert()
        .success();

    readme_command(PROJECT_ROOT)
        .args(["--check", "-o", readme.to_str().unwrap()])
        .assert()
        .success()
        .stdout("");
}

#[test]
fn check_fails_when_readme_is_out_of_date() {
    let tmp = TempDir::new("check-out-of-date");
    let readme = tmp.path().join("README.md");
    fs::write(&readme, "stale\n").unwrap();

    readme_command(PROJECT_ROOT)
        .args(["--check", "-o", readme.to_str().unwrap()])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("is out of date"));

    // A failed check must not rewrite the file.
    assert_eq!(fs::read_to_string(&readme).unwrap(), "stale\n");
}

#[test]
fn check_fails_when_readme_is_missing() {
    let tmp = TempDir::new("check-missing");
    let readme = tmp.path().join("README.md");

    readme_command(PROJECT_ROOT)
        .args(["--check", "-o", readme.to_str().unwrap()])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("does not exist"));

    // A missing file is reported, not created.
    assert!(!readme.exists());
}

#[test]
fn check_compares_readme_at_the_project_root_by_default() {
    let tmp = TempDir::new("check-project-root");
    let root = tmp.path();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"check-fixture\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    fs::write(
        root.join("src/lib.rs"),
        "//! Checked from the project root.\n",
    )
    .unwrap();
    fs::write(root.join("README.md"), "stale\n").unwrap();

    readme_command(root.to_str().unwrap())
        .arg("--check")
        .assert()
        .failure()
        .stderr(contains("is out of date"));

    // The generated readme ends with the newline `cargo readme -o` writes.
    fs::write(
        root.join("README.md"),
        "# check-fixture\n\nChecked from the project root.\n",
    )
    .unwrap();

    readme_command(root.to_str().unwrap())
        .arg("--check")
        .assert()
        .success()
        .stdout("");
}
