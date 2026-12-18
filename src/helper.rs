use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use cargo_readme::get_manifest;
use cargo_readme::project;

const DEFAULT_TEMPLATE: &str = "README.tpl";
const DEFAULT_README: &str = "README.md";

/// Get the project root from given path or defaults to current directory
///
/// The given path is appended to the current directory if is a relative path, otherwise it is used
/// as is. If no path is given, the current directory is used.
/// A `Cargo.toml` file must be present is the root directory.
pub fn get_project_root(given_root: Option<&str>) -> Result<PathBuf, String> {
    project::get_root(given_root)
}

/// Get the source file from which the doc comments will be extracted
///
/// A given path is resolved from the current directory, like every other path on the command
/// line; only the entrypoint fallback is looked up inside the project root.
pub fn get_source(project_root: &Path, input: Option<&str>) -> Result<File, String> {
    match input {
        Some(input) => {
            File::open(input).map_err(|e| format!("Could not open file '{}': {}", input, e))
        }
        None => find_entrypoint(project_root),
    }
}

/// Get the destination file where the result will be output to
pub fn get_dest(output: Option<&str>) -> Result<Option<File>, String> {
    match output {
        Some(filename) => File::create(filename)
            .map(Some)
            .map_err(|e| format!("Could not create output file '{}': {}", filename, e)),
        None => Ok(None),
    }
}

/// Get the template file that will be used to render the output
///
/// A given path is resolved from the current directory; the default `README.tpl` is a project
/// file, so it keeps being looked up next to `Cargo.toml`.
pub fn get_template_file(
    project_root: &Path,
    template: Option<&str>,
) -> Result<Option<File>, String> {
    match template {
        // template path was given, try to read it
        Some(template) => File::open(template)
            .map(Some)
            .map_err(|e| format!("Could not open template file '{}': {}", template, e)),
        // try to read the default template file
        None => {
            let template = project_root.join(DEFAULT_TEMPLATE);
            match File::open(&template) {
                Ok(file) => Ok(Some(file)),
                // do not generate an error on file not found
                Err(ref e) if e.kind() != ErrorKind::NotFound => Err(format!(
                    "Could not open template file '{}': {}",
                    DEFAULT_TEMPLATE, e
                )),
                // default template not found, return `None`
                _ => Ok(None),
            }
        }
    }
}

/// Write result to output, either stdout or destination file
pub fn write_output(dest: &mut Option<File>, readme: String) -> Result<(), String> {
    match dest.as_mut() {
        Some(dest) => {
            let mut bytes = readme.into_bytes();
            // Append new line at end of file to match behavior of `cargo readme > README.md`
            bytes.push(b'\n');

            dest.write_all(&bytes)
                .map(|_| ())
                .map_err(|e| format!("Could not write to output file: {}", e))?;
        }
        None => println!("{}", readme),
    }

    Ok(())
}

/// Get the file that `--check` compares the generated readme against
///
/// A given `--output` path is used as is; otherwise the readme is expected next to `Cargo.toml`.
pub fn get_check_target(project_root: &Path, output: Option<&str>) -> PathBuf {
    match output {
        Some(output) => PathBuf::from(output),
        None => project_root.join(DEFAULT_README),
    }
}

/// Check that a file already holds the generated readme
///
/// The comparison mirrors `write_output`: a generated file ends with a newline.
pub fn check_output(target: &Path, readme: String) -> Result<(), String> {
    let current = fs::read_to_string(target).map_err(|e| match e.kind() {
        ErrorKind::NotFound => format!(
            "'{}' does not exist; run `cargo readme -o {}` to create it",
            target.display(),
            target.display()
        ),
        _ => format!("Could not read file '{}': {}", target.display(), e),
    })?;

    if current == format!("{readme}\n") {
        Ok(())
    } else {
        Err(format!(
            "'{}' is out of date; run `cargo readme -o {}` to update it",
            target.display(),
            target.display()
        ))
    }
}

/// Find the default entrypoiny to read the doc comments from
///
/// Try to read entrypoint in the following order:
/// - src/lib.rs
/// - src/main.rs
/// - file defined in the `[lib]` section of Cargo.toml
/// - file defined in the `[[bin]]` section of Cargo.toml, if there is only one
///   - if there is more than one `[[bin]]`, an error is returned
pub fn find_entrypoint(current_dir: &Path) -> Result<File, String> {
    let manifest = get_manifest(current_dir)?;
    let entrypoint = project::find_entrypoint(current_dir, &manifest)?;

    File::open(current_dir.join(entrypoint)).map_err(|e| format!("{}", e))
}
