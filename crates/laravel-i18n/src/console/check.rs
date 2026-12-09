use std::collections::BTreeSet;
use std::path::PathBuf;

use laravel::console::{Console, command};

use super::tree::Tree;
use super::usage::Usage;
use crate::plural::Rule;

#[command(
    "lang:check",
    about = "Check the translation files for missing keys, unused keys, placeholder mismatches and plural forms"
)]
pub async fn check(
    #[arg(
        long = "path",
        value_name = "PATH",
        help = "A directory to search for key usage, relative to the application [default: src, resources]"
    )]
    paths: Vec<PathBuf>,
    #[arg(
        long = "ignore",
        value_name = "PREFIX",
        help = "A key prefix used dynamically, never reported as unused"
    )]
    ignored: Vec<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let tree = Tree::load()?;
    let usage = Usage::scan(&paths)?;
    let problems = problems(&tree, &usage, &ignored);

    if problems.is_empty() {
        console.success(format!(
            "The translations of {} locales are complete.",
            tree.locales.len()
        ));
        return Ok(0);
    }

    console.table(
        ["Locale", "Key", "Problem"],
        problems
            .iter()
            .map(|problem| [&problem.locale, &problem.key, &problem.description]),
    );
    console.error(format!("Found {} translation problems.", problems.len()));

    Ok(1)
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Problem {
    key: String,
    locale: String,
    description: String,
}

fn problems(tree: &Tree, usage: &Usage, ignored: &[String]) -> BTreeSet<Problem> {
    let mut problems = BTreeSet::new();
    let mut report = |locale: &str, key: &str, description: String| {
        problems.insert(Problem {
            key: key.to_owned(),
            locale: locale.to_owned(),
            description,
        });
    };

    for (group, strings) in tree.reference() {
        for source_key in strings.keys() {
            let key = format!("{group}.{source_key}");
            let Some(reference) = tree.message(&tree.fallback, group, source_key) else {
                continue;
            };

            if !usage.literals.contains(&key) && !ignored.iter().any(|prefix| key.starts_with(prefix.as_str())) {
                report(
                    &tree.fallback,
                    &key,
                    "isn't used in Rust, JavaScript or templates".to_owned(),
                );
            }

            for locale in &tree.locales {
                let Some(message) = tree.message(locale, group, source_key) else {
                    report(locale, &key, "is missing".to_owned());
                    continue;
                };

                if locale != &tree.fallback && message.placeholders() != reference.placeholders() {
                    report(
                        locale,
                        &key,
                        format!(
                            "has the placeholders {} but `{}` has {}",
                            list(&message.placeholders()),
                            tree.fallback,
                            list(&reference.placeholders()),
                        ),
                    );
                }

                let expected = Rule::for_locale(locale).map(Rule::forms);
                if let (true, Some(expected), Some(found)) =
                    (reference.is_plural(), expected, message.positional_forms())
                    && found != expected
                {
                    report(
                        locale,
                        &key,
                        format!("has {found} plural forms but `{locale}` needs {expected}"),
                    );
                }
            }
        }
    }

    for locale in tree.locales.iter().filter(|locale| **locale != tree.fallback) {
        for (group, strings) in tree.groups(locale) {
            for source_key in strings.keys() {
                if !tree.has(&tree.fallback, group, source_key) {
                    report(
                        locale,
                        &format!("{group}.{source_key}"),
                        format!("isn't in the fallback locale `{}`", tree.fallback),
                    );
                }
            }
        }
    }

    for key in usage.calls.keys() {
        let (group, source_key) = key.split_once('.').unwrap_or((key, ""));
        if !tree.has(&tree.fallback, group, source_key) {
            report(
                &tree.fallback,
                key,
                "is used but isn't defined: run `lang:sync` to add it".to_owned(),
            );
        }
    }

    problems
}

fn list(placeholders: &BTreeSet<&str>) -> String {
    if placeholders.is_empty() {
        return "none".to_owned();
    }
    placeholders
        .iter()
        .map(|name| format!(":{name}"))
        .collect::<Vec<_>>()
        .join(", ")
}
