use std::collections::BTreeSet;
use std::path::PathBuf;

use laravel::console::{Console, command};
use serde::Serialize;
use serde_json::{Map, Value};

use super::tree::Tree;
use super::usage::Usage;

const UNTRANSLATED: &str = "[untranslated] ";

#[command(
    "lang:sync",
    about = "Add the keys your code uses to the fallback locale, and the fallback's keys to the other locales, marked as untranslated"
)]
pub async fn sync(
    #[arg(
        long = "path",
        value_name = "PATH",
        help = "A directory to search for key usage, relative to the application [default: src, resources]"
    )]
    paths: Vec<PathBuf>,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut added = define_used_keys(&Tree::load()?, &Usage::scan(&paths)?, console)?;
    let tree = Tree::load()?;

    for locale in tree.locales.iter().filter(|locale| **locale != tree.fallback) {
        for (group, _) in tree.reference() {
            let reference = read(&tree.file(&tree.fallback, group))?;
            let path = tree.file(locale, group);
            let mut translation = if path.exists() { read(&path)? } else { Map::new() };

            let count = merge(&reference, &mut translation);
            if count == 0 {
                continue;
            }

            write(&tree, &path, &translation, count, console)?;
            added += count;
        }
    }

    if added == 0 {
        console.success("Every locale has every key.");
    } else {
        console.success(format!(
            "Added {added} untranslated keys. Search for `{}` to translate them.",
            UNTRANSLATED.trim()
        ));
    }

    Ok(())
}

fn define_used_keys(tree: &Tree, usage: &Usage, console: &mut Console) -> laravel::Result<usize> {
    let undefined: Vec<(&str, &str, &BTreeSet<String>)> = usage
        .calls
        .iter()
        .filter_map(|(key, parameters)| {
            let (group, key) = key.split_once('.')?;
            (!tree.has(&tree.fallback, group, key)).then_some((group, key, parameters))
        })
        .collect();

    let mut added = 0;
    let groups: BTreeSet<&str> = undefined.iter().map(|(group, ..)| *group).collect();
    for group in groups {
        let path = tree.file(&tree.fallback, group);
        let mut strings = if path.exists() { read(&path)? } else { Map::new() };

        let count = undefined
            .iter()
            .filter(|(of, ..)| *of == group)
            .filter(|(_, key, parameters)| {
                let defined = define(&mut strings, key, placeholder(key, parameters));
                if !defined {
                    console.warn(format!(
                        "`{group}.{key}` can't be added: part of it is already a message in {}",
                        tree.relative(&path).display()
                    ));
                }
                defined
            })
            .count();

        if count > 0 {
            write(tree, &path, &strings, count, console)?;
            added += count;
        }
    }

    Ok(added)
}

fn define(strings: &mut Map<String, Value>, key: &str, message: String) -> bool {
    match key.split_once('.') {
        None => {
            let free = !strings.contains_key(key);
            if free {
                strings.insert(key.to_owned(), Value::String(message));
            }
            free
        }
        Some((parent, rest)) => {
            let children = strings.entry(parent).or_insert_with(|| Value::Object(Map::new()));
            match children {
                Value::Object(children) => define(children, rest, message),
                _ => false,
            }
        }
    }
}

fn placeholder(key: &str, parameters: &BTreeSet<String>) -> String {
    let name = key.rsplit('.').next().unwrap_or(key).replace(['_', '-'], " ");
    let mut characters = name.chars();
    let mut message: String = characters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(characters)
        .collect();

    for parameter in parameters {
        message.push_str(" :");
        message.push_str(parameter);
    }
    format!("{UNTRANSLATED}{message}")
}

fn write(
    tree: &Tree,
    path: &std::path::Path,
    strings: &Map<String, Value>,
    count: usize,
    console: &mut Console,
) -> laravel::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, pretty(strings)?)?;
    console.step(format!("Added {count} keys to {}", tree.relative(path).display()));
    Ok(())
}

fn read(path: &std::path::Path) -> laravel::Result<Map<String, Value>> {
    match serde_json::from_slice(&std::fs::read(path)?)? {
        Value::Object(map) => Ok(map),
        _ => Err(laravel::Error::msg(format!("`{}` isn't a JSON object", path.display()))),
    }
}

fn merge(reference: &Map<String, Value>, translation: &mut Map<String, Value>) -> usize {
    reference
        .iter()
        .map(|(key, value)| match (value, translation.get_mut(key)) {
            (Value::Object(children), Some(Value::Object(existing))) => merge(children, existing),
            (_, Some(_)) => 0,
            (value, None) => {
                let (marked, count) = untranslated(value);
                translation.insert(key.clone(), marked);
                count
            }
        })
        .sum()
}

fn untranslated(value: &Value) -> (Value, usize) {
    match value {
        Value::String(text) if text.starts_with(UNTRANSLATED) => (value.clone(), 1),
        Value::String(text) => (Value::String(format!("{UNTRANSLATED}{text}")), 1),
        Value::Object(children) => {
            let mut count = 0;
            let marked = children
                .iter()
                .map(|(key, child)| {
                    let (child, added) = untranslated(child);
                    count += added;
                    (key.clone(), child)
                })
                .collect();
            (Value::Object(marked), count)
        }
        other => (other.clone(), 0),
    }
}

fn pretty(value: &Map<String, Value>) -> laravel::Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut serializer =
        serde_json::Serializer::with_formatter(&mut output, serde_json::ser::PrettyFormatter::with_indent(b"    "));
    value.serialize(&mut serializer)?;
    output.push(b'\n');
    Ok(output)
}
