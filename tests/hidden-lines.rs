use assert_cmd::Command;

const EXPECTED: &str = r#"# hidden-lines

A test project with hidden and escaped lines.

```rust
let visible = 1;
# let escaped = 2;
#tag
```
"#;

#[test]
fn hidden_and_escaped_lines_match_rustdoc() {
    let args = [
        "readme",
        "--project-root",
        "tests/hidden-lines",
        "--no-template",
        "--no-badges",
        "--no-license",
    ];

    Command::cargo_bin(env!("CARGO_PKG_NAME"))
        .unwrap()
        .args(args)
        .assert()
        .success()
        .stdout(EXPECTED);
}
