use assert_cmd::Command;

const EXPECTED: &str = "# project-with-description

A test project with a description provided.

Docs from the fixture's sources.\n";

#[test]
fn template_with_description() {
    let args = [
        "readme",
        "--project-root",
        "tests/project-with-description",
        "--template",
        "tests/project-with-description/README.tpl",
    ];

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(args)
        .assert()
        .success()
        .stdout(EXPECTED);
}
