use crate::config::Manifest;
use crate::readme::ReadmeOptions;

/// Renders the template
///
/// This is not a real template engine, it just processes a few substitutions.
pub fn render(
    template: Option<String>,
    readme: String,
    cargo: &Manifest,
    options: ReadmeOptions,
) -> Result<String, String> {
    if let Some(template) = template {
        let badges: Vec<&str> = cargo.badges.iter().map(AsRef::as_ref).collect();
        let badges: &[&str] = badges.as_ref();

        process_template(TemplateInput {
            template: &template,
            readme: &readme,
            title: &cargo.name,
            badges,
            license: cargo.license.as_deref(),
            description: cargo.description.as_deref(),
            version: &cargo.version,
        })
    } else {
        process_string(readme, cargo, options)
    }
}

/// The values substituted into a template
///
/// Each field maps to one placeholder: `readme` to `{{readme}}`, `title` to `{{crate}}`,
/// `badges` to `{{badges}}`, `license` to `{{license}}`, `description` to `{{description}}`,
/// and `version` to `{{version}}`.
///
/// Bundling these keeps `process_template` free of a long run of positional arguments, where
/// the `Option<&str>` fields in particular are easy to transpose at the call site.
#[derive(Default)]
struct TemplateInput<'a> {
    /// Template text containing the placeholders
    template: &'a str,
    /// Documentation extracted from the rust docs
    readme: &'a str,
    /// Crate name defined in `Cargo.toml`
    title: &'a str,
    /// Badges defined in `Cargo.toml`
    badges: &'a [&'a str],
    /// License defined in `Cargo.toml`
    license: Option<&'a str>,
    /// Description defined in `Cargo.toml`
    description: Option<&'a str>,
    /// Version defined in `Cargo.toml`
    version: &'a str,
}

/// Process the substitutions of the template
fn process_template(input: TemplateInput) -> Result<String, String> {
    let mut template = input.template.trim_end_matches("\n").to_owned();

    if !template.contains("{{readme}}") {
        return Err("Missing `{{readme}}` in template".to_owned());
    }

    if template.contains("{{crate}}") {
        template = template.replace("{{crate}}", input.title);
    }

    if template.contains("{{badges}}") {
        if input.badges.is_empty() {
            let msg = "`{{badges}}` was found in template but no badges were provided";
            eprintln!("Warn: {msg}");
        }
        let badges = input.badges.join("\n");
        template = template.replace("{{badges}}", &badges);
    }

    if template.contains("{{license}}") {
        if input.license.is_none() {
            let msg = "`{{license}}` was found in template but no license was provided";
            eprintln!("Warn: {msg}");
        }
        template = template.replace("{{license}}", input.license.unwrap_or(""));
    }

    if template.contains("{{description}}") {
        if input.description.is_none() {
            let msg = "`{{description}}` was found in template but no description was provided";
            eprintln!("Warn: {msg}");
        }
        template = template.replace("{{description}}", input.description.unwrap_or(""));
    }

    template = template.replace("{{version}}", input.version);

    let result = template.replace("{{readme}}", input.readme);
    Ok(result)
}

/// Process output without template
fn process_string(
    mut readme: String,
    cargo: &Manifest,
    options: ReadmeOptions,
) -> Result<String, String> {
    if options.add_title {
        readme = prepend_title(readme, &cargo.name);
    }

    if options.add_badges {
        let badges: Vec<&str> = cargo.badges.iter().map(AsRef::as_ref).collect();
        readme = prepend_badges(readme, &badges);
    }

    if options.add_license {
        if let Some(license) = cargo.license.as_deref() {
            readme = append_license(readme, license);
        }
    }

    Ok(readme)
}

/// Prepend badges to output string
fn prepend_badges(readme: String, badges: &[&str]) -> String {
    if !badges.is_empty() {
        let badges = badges.join("\n");
        if !readme.is_empty() {
            format!("{}\n\n{}", badges, readme)
        } else {
            badges
        }
    } else {
        readme
    }
}

/// Prepend title (crate name) to output string
fn prepend_title(readme: String, crate_name: &str) -> String {
    let title = format!("# {}", crate_name);
    if !readme.trim().is_empty() {
        format!("{}\n\n{}", title, readme)
    } else {
        title
    }
}

/// Append license to output string
fn append_license(readme: String, license: &str) -> String {
    let license = format!("License: {}", license);
    if !readme.trim().is_empty() {
        format!("{}\n\n{}", readme, license)
    } else {
        license
    }
}

#[cfg(test)]
mod tests {
    use super::TemplateInput;
    use crate::config::Manifest;
    use crate::readme::ReadmeOptions;

    const TEMPLATE_MINIMAL: &str = "{{readme}}";
    const TEMPLATE_WITH_TITLE: &str = "# {{crate}}\n\n{{readme}}";
    const TEMPLATE_WITH_BADGES: &str = "{{badges}}\n\n{{readme}}";
    const TEMPLATE_WITH_LICENSE: &str = "{{readme}}\n\n{{license}}";
    const TEMPLATE_WITH_DESCRIPTION: &str = "{{readme}}\n\n{{description}}";
    const TEMPLATE_WITH_VERSION: &str = "{{readme}}\n\n{{version}}";
    const TEMPLATE_FULL: &str =
        "{{badges}}\n\n# {{crate}}\n\n{{readme}}\n\n{{description}}\n\n{{license}}\n\n{{version}}";

    // process template
    #[test]
    fn template_without_readme_should_fail() {
        let result = super::process_template(TemplateInput::default());
        assert!(result.is_err());
        assert_eq!("Missing `{{readme}}` in template", result.unwrap_err());
    }

    #[test]
    fn template_with_badge_tag_but_missing_badges_should_warn() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_BADGES,
            readme: "readme",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("\n\nreadme", result.unwrap());
    }

    #[test]
    fn template_with_license_tag_but_missing_license_should_warn() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_LICENSE,
            readme: "readme",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme\n\n", result.unwrap());
    }

    #[test]
    fn template_minimal() {
        let input = TemplateInput {
            template: TEMPLATE_MINIMAL,
            readme: "readme",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme", result.unwrap());
    }

    #[test]
    fn template_with_title() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_TITLE,
            readme: "readme",
            title: "title",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("# title\n\nreadme", result.unwrap());
    }

    #[test]
    fn template_with_badges() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_BADGES,
            readme: "readme",
            badges: &["badge1", "badge2"],
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("badge1\nbadge2\n\nreadme", result.unwrap());
    }

    #[test]
    fn template_with_license() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_LICENSE,
            readme: "readme",
            license: Some("license"),
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme\n\nlicense", result.unwrap());
    }

    #[test]
    fn template_with_description_tag_but_missing_description_should_warn() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_DESCRIPTION,
            readme: "readme",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme\n\n", result.unwrap());
    }

    #[test]
    fn template_with_description() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_DESCRIPTION,
            readme: "readme",
            description: Some("description"),
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme\n\ndescription", result.unwrap());
    }

    #[test]
    fn template_with_version() {
        let input = TemplateInput {
            template: TEMPLATE_WITH_VERSION,
            readme: "readme",
            version: "3.0.1",
            ..Default::default()
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!("readme\n\n3.0.1", result.unwrap());
    }

    #[test]
    fn template_full() {
        let input = TemplateInput {
            template: TEMPLATE_FULL,
            readme: "readme",
            title: "title",
            badges: &["badge1", "badge2"],
            license: Some("license"),
            description: Some("description"),
            version: "3.0.2",
        };
        let result = super::process_template(input);
        assert!(result.is_ok());
        assert_eq!(
            "badge1\nbadge2\n\n# title\n\nreadme\n\ndescription\n\nlicense\n\n3.0.2",
            result.unwrap()
        );
    }

    // process string
    #[test]
    fn render_minimal() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("", &[], None),
            options(false, false, false),
        );
        assert!(result.is_ok());
        assert_eq!("readme", result.unwrap());
    }

    #[test]
    fn render_title() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("title", &[], None),
            options(true, false, false),
        );
        assert!(result.is_ok());
        assert_eq!("# title\n\nreadme", result.unwrap());
    }

    #[test]
    fn render_badges() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("", &["badge1", "badge2"], None),
            options(false, true, false),
        );
        assert!(result.is_ok());
        assert_eq!("badge1\nbadge2\n\nreadme", result.unwrap());
    }

    #[test]
    fn render_license() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("", &[], Some("license")),
            options(false, false, true),
        );
        assert!(result.is_ok());
        assert_eq!("readme\n\nLicense: license", result.unwrap());
    }

    #[test]
    fn render_full() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("title", &["badge1", "badge2"], Some("license")),
            options(true, true, true),
        );
        assert!(result.is_ok());
        assert_eq!(
            "badge1\nbadge2\n\n# title\n\nreadme\n\nLicense: license",
            result.unwrap()
        );
    }

    #[test]
    fn render_nothing() {
        let result = super::process_string(
            "readme".to_owned(),
            &manifest("title", &["badge1", "badge2"], Some("license")),
            options(false, false, false),
        );
        assert!(result.is_ok());
        assert_eq!("readme", result.unwrap());
    }

    // prepend badges
    #[test]
    fn prepend_badges_with_filled_readme_and_non_empty_badges() {
        let result = super::prepend_badges("readme".into(), &["badge1", "badge2"]);
        assert_eq!("badge1\nbadge2\n\nreadme", result);
    }

    #[test]
    fn prepend_badges_with_empty_readme_and_non_empty_badges() {
        let result = super::prepend_badges("".into(), &["badge1", "badge2"]);
        assert_eq!("badge1\nbadge2", result);
    }

    #[test]
    fn prepend_badges_with_filled_readme_and_empty_badges() {
        let result = super::prepend_badges("readme".into(), &[]);
        assert_eq!("readme", result);
    }

    #[test]
    fn prepend_badges_with_empty_readme_and_empty_badges() {
        let result = super::prepend_badges("".into(), &[]);
        assert_eq!("", result);
    }

    // prepend title
    #[test]
    fn prepend_title_with_filled_readme() {
        let result = super::prepend_title("readme".into(), "title");
        assert_eq!("# title\n\nreadme", result);
    }

    #[test]
    fn prepend_title_with_empty_readme() {
        let result = super::prepend_title("".into(), "title");
        assert_eq!("# title", result);
    }

    // append license
    #[test]
    fn append_license_with_filled_readme() {
        let result = super::append_license("readme".into(), "license");
        assert_eq!("readme\n\nLicense: license", result);
    }

    #[test]
    fn append_license_with_empty_readme() {
        let result = super::append_license("".into(), "license");
        assert_eq!("License: license", result);
    }

    // helpers
    /// Build a manifest with only the fields the output processors read.
    fn manifest(name: &str, badges: &[&str], license: Option<&str>) -> Manifest {
        Manifest {
            name: name.to_owned(),
            description: None,
            license: license.map(ToOwned::to_owned),
            lib: None,
            bin: Vec::new(),
            badges: badges.iter().map(|badge| badge.to_string()).collect(),
            version: String::new(),
        }
    }

    fn options(add_title: bool, add_badges: bool, add_license: bool) -> ReadmeOptions {
        ReadmeOptions {
            add_title,
            add_badges,
            add_license,
            ..Default::default()
        }
    }
}
