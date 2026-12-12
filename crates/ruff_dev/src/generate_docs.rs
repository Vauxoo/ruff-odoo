//! Generate Markdown documentation for applicable rules.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use anyhow::Result;
use itertools::Itertools;
use regex::{Captures, Regex};
use ruff_linter::codes::{NoqaCode, RuleStatus};
use strum::IntoEnumIterator;

use ruff_linter::registry::{Linter, Rule, RuleNamespace};
use ruff_linter::{FixAvailability, RULE_NAME_REDIRECTS};
use ruff_options_metadata::{OptionEntry, OptionsMetadata};
use ruff_workspace::options::Options;

use crate::ROOT_DIR;

pub(crate) fn rule_redirects() -> BTreeMap<String, String> {
    let mut redirects = BTreeMap::new();
    for rule in Rule::iter() {
        if let Some(code) = rule.noqa_code() {
            let code = code.to_string();
            let target = format!("rules/{}.md", rule.name());
            redirects.insert(format!("rules/{code}.md"), target.clone());
            redirects.insert(format!("rules/{}.md", code.to_ascii_lowercase()), target);
        }
    }
    for &(old_name, rule) in RULE_NAME_REDIRECTS {
        redirects.insert(
            format!("rules/{old_name}.md"),
            format!("rules/{}.md", rule.name()),
        );
    }
    redirects
}

#[derive(clap::Args)]
pub(crate) struct Args {
    /// Write the generated docs to stdout (rather than to the filesystem).
    #[arg(long)]
    pub(crate) dry_run: bool,
}

/// The GitHub repository that a generated rule page links back to.
///
/// Rule pages carry three links that are repository-specific: the release the rule
/// was introduced in, a search for related issues, and the rule's source file. This
/// fork publishes a second docs site covering only its own `OD`/`OAPP` rules,
/// whose sources and issues live in `Vauxoo/ruff-odoo`; pointing those links at
/// `astral-sh/ruff` would send readers to files and issues that don't exist there.
#[derive(Copy, Clone)]
pub(crate) struct Repository {
    /// The `owner/name` slug, e.g. `astral-sh/ruff`.
    pub(crate) slug: &'static str,

    /// Whether the repository publishes a release tag matching the version a rule
    /// records in its `since` metadata, so that version can link straight to its tag
    /// rather than to the repository's release list.
    pub(crate) release_tags: bool,
}

pub(crate) const UPSTREAM: Repository = Repository {
    slug: "astral-sh/ruff",
    release_tags: true,
};

pub(crate) fn main(args: &Args) -> Result<()> {
    for rule in Rule::iter() {
        // The `OD`/`OAPP` rules appear on the upstream-shaped site too, but they
        // belong to the fork, so their links have to point there — an upstream
        // release tag for a four-component fork version does not exist.
        let repository = match rule.noqa_code().as_ref().map(NoqaCode::prefix) {
            Some("OD" | "OAPP") => crate::generate_odoo_docs::FORK,
            _ => UPSTREAM,
        };

        let output = generate_rule_doc(rule, repository);
        let filename = PathBuf::from(ROOT_DIR)
            .join("docs")
            .join("rules")
            .join(&*rule.name())
            .with_extension("md");

        if args.dry_run {
            println!("{output}");
        } else {
            fs::create_dir_all("docs/rules")?;
            fs::write(filename, output)?;
        }
    }
    Ok(())
}

/// Render the Markdown page for `rule`.
///
/// The page is written for a docs directory laid out like `docs/`: the links it emits
/// assume sibling `rules.md`, `preview.md` and `settings.md` pages one level up from
/// the rule page itself.
pub(crate) fn generate_rule_doc(rule: Rule, repository: Repository) -> String {
    let explanation = rule.explanation();
    let mut output = String::new();

    let _ = writeln!(&mut output, "# {}", rule.name_and_code());

    let status = rule.status();
    let since = match status {
        RuleStatus::Stable { since }
        | RuleStatus::Preview { since }
        | RuleStatus::Deprecated { since }
        | RuleStatus::Removed { since } => since,
    };
    let slug = repository.slug;
    let version_link = if repository.release_tags {
        format!(r#"<a href="https://github.com/{slug}/releases/tag/{since}">{since}</a>"#)
    } else {
        format!(r#"<a href="https://github.com/{slug}/releases">{since}</a>"#)
    };
    let status_text = match status {
        RuleStatus::Stable { .. } => format!("Added in {version_link}"),
        RuleStatus::Preview { .. } => format!("Preview (since {version_link})"),
        RuleStatus::Deprecated { .. } => format!("Deprecated (since {version_link})"),
        RuleStatus::Removed { .. } => format!("Removed (since {version_link})"),
    };

    let issue_search = format!(
        "(%27{encoded_name}%27{code})",
        encoded_name = url::form_urlencoded::byte_serialize(rule.name().as_str().as_bytes())
            .collect::<String>(),
        code = rule
            .noqa_code()
            .map_or_default(|code| format!("%20OR%20{code}")),
    );

    let _ = writeln!(
        &mut output,
        r#"<small>
{status_text} ·
Category: [{category}](../rules.md?category={category}) ·
<a href="https://github.com/{slug}/issues?q=sort%3Aupdated-desc%20is%3Aissue%20is%3Aopen%20{issue_search}" target="_blank">Related issues</a> ·
<a href="https://github.com/{slug}/blob/main/{file}#L{line}" target="_blank">View source</a>
</small>

"#,
        category = rule.category(),
        file = url::form_urlencoded::byte_serialize(rule.file().replace('\\', "/").as_bytes())
            .collect::<String>(),
        line = rule.line(),
    );
    if let Some(linter) = rule
        .noqa_code()
        .and_then(|code| Linter::parse_code(&code.to_string()).map(|(linter, _)| linter))
        .filter(|linter| linter.url().is_some())
    {
        let common_prefix: String = match linter.common_prefix() {
            "" => linter
                .upstream_categories()
                .unwrap()
                .iter()
                .map(|c| c.prefix)
                .join("-"),
            prefix => prefix.to_string(),
        };
        let anchor = format!(
            "{}-{}",
            linter.name().to_lowercase(),
            common_prefix.to_lowercase()
        );

        let _ = write!(
            output,
            "Derived from the **[{}](../rules.md#{})** linter.",
            linter.name(),
            anchor,
        );
        output.push('\n');
        output.push('\n');
    }

    if rule.is_deprecated() {
        output.push_str(
            r"**Warning: This rule is deprecated and will be removed in a future release.**",
        );
        output.push('\n');
        output.push('\n');
    }

    if rule.is_removed() {
        output.push_str(
            r"**Warning: This rule has been removed and its documentation is only available for historical reasons.**",
        );
        output.push('\n');
        output.push('\n');
    }

    let fix_availability = rule.fixable();
    if matches!(
        fix_availability,
        FixAvailability::Always | FixAvailability::Sometimes
    ) {
        output.push_str(&fix_availability.to_string());
        output.push('\n');
        output.push('\n');
    }

    if rule.is_preview() {
        output.push_str(
            r"This rule is unstable and in [preview](../preview.md). The `--preview` flag is required for use.",
        );
        output.push('\n');
        output.push('\n');
    }

    process_documentation(explanation.trim(), &mut output, rule.name().as_str());

    output
}

fn process_documentation(documentation: &str, out: &mut String, rule_name: &str) {
    let mut in_options = false;
    let mut after = String::new();
    let mut referenced_options = HashSet::new();

    // HACK: This is an ugly regex hack that's necessary because mkdocs uses
    // a non-CommonMark-compliant Markdown parser, which doesn't support code
    // tags in link definitions
    // (see https://github.com/Python-Markdown/markdown/issues/280).
    let documentation = Regex::new(r"\[`([^`]*?)`]($|[^\[(])").unwrap().replace_all(
        documentation,
        |caps: &Captures| {
            format!(
                "[`{option}`][{option}]{sep}",
                option = &caps[1],
                sep = &caps[2]
            )
        },
    );

    for line in documentation.split_inclusive('\n') {
        if line.starts_with("## ") {
            in_options = line == "## Options\n";
        } else if in_options {
            if let Some(rest) = line.strip_prefix("- `") {
                let option = rest.trim_end().trim_end_matches('`');

                match Options::metadata().find(option) {
                    Some(OptionEntry::Field(field)) => {
                        if field.deprecated.is_some() {
                            eprintln!("Rule {rule_name} references deprecated option {option}.");
                        }
                    }
                    Some(_) => {}
                    None => {
                        panic!("Unknown option {option} referenced by rule {rule_name}");
                    }
                }

                let anchor = option.replace('.', "_");
                let _ = writeln!(out, "- [`{option}`][{option}]");
                let _ = writeln!(&mut after, "[{option}]: ../settings.md#{anchor}");
                referenced_options.insert(option);

                continue;
            }
        }

        out.push_str(line);
    }

    let re = Regex::new(r"\[`([^`]*?)`]\[(.*?)]").unwrap();
    for (_, [option, _]) in re.captures_iter(&documentation).map(|c| c.extract()) {
        if let Some(OptionEntry::Field(field)) = Options::metadata().find(option) {
            if referenced_options.insert(option) {
                let anchor = option.replace('.', "_");
                let _ = writeln!(&mut after, "[{option}]: ../settings.md#{anchor}");
            }
            if field.deprecated.is_some() {
                eprintln!("Rule {rule_name} references deprecated option {option}.");
            }
        }
    }

    if !after.is_empty() {
        out.push('\n');
        out.push('\n');
        out.push_str(&after);
    }
}

#[cfg(test)]
mod tests {
    use super::process_documentation;

    #[test]
    fn test_process_documentation() {
        let mut output = String::new();
        process_documentation(
            "
See also [`lint.mccabe.max-complexity`] and [`lint.task-tags`].
Something [`else`][other]. Some [link](https://example.com).

## Options

- `lint.task-tags`
- `lint.mccabe.max-complexity`

[other]: http://example.com.",
            &mut output,
            "example",
        );
        assert_eq!(
            output,
            "
See also [`lint.mccabe.max-complexity`][lint.mccabe.max-complexity] and [`lint.task-tags`][lint.task-tags].
Something [`else`][other]. Some [link](https://example.com).

## Options

- [`lint.task-tags`][lint.task-tags]
- [`lint.mccabe.max-complexity`][lint.mccabe.max-complexity]

[other]: http://example.com.

[lint.task-tags]: ../settings.md#lint_task-tags
[lint.mccabe.max-complexity]: ../settings.md#lint_mccabe_max-complexity
"
        );
    }
}
