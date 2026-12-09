use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

const SOURCE_EXTENSIONS: &[&str] = &["rs", "ts", "tsx", "js", "jsx", "mjs", "vue", "svelte", "html"];
const SKIPPED_DIRECTORIES: &[&str] = &["node_modules", "target", "vendor", "build"];
const TRANSLATING_FUNCTIONS: &[&str] = &["t", "t!", "trans", "trans_with"];

#[derive(Default)]
pub(crate) struct Usage {
    pub(crate) literals: HashSet<String>,
    pub(crate) calls: BTreeMap<String, BTreeSet<String>>,
}

impl Usage {
    pub(crate) fn scan(paths: &[PathBuf]) -> laravel::Result<Self> {
        let base = laravel::config().app.base_path.clone();
        let defaults = [PathBuf::from("src"), PathBuf::from("resources")];
        let roots = if paths.is_empty() { &defaults[..] } else { paths };

        let mut usage = Self::default();
        for root in roots {
            let root = base.join(root);
            if root.exists() {
                usage.collect(&root)?;
            }
        }
        Ok(usage)
    }

    fn collect(&mut self, path: &Path) -> laravel::Result<()> {
        if path.is_dir() {
            let skipped = path
                .file_name()
                .is_some_and(|name| SKIPPED_DIRECTORIES.iter().any(|skipped| name == *skipped));
            if !skipped {
                for entry in std::fs::read_dir(path)? {
                    self.collect(&entry?.path())?;
                }
            }
            return Ok(());
        }

        let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
        let extension = path
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or_default();
        if name.ends_with(".d.ts") || !SOURCE_EXTENSIONS.contains(&extension) {
            return Ok(());
        }

        let contents = std::fs::read_to_string(path)?;
        self.literals.extend(quoted(&contents).map(str::to_owned));
        for (key, parameters) in calls(&contents) {
            self.calls.entry(key.to_owned()).or_default().extend(parameters);
        }
        Ok(())
    }
}

fn quoted(contents: &str) -> impl Iterator<Item = &str> {
    contents.lines().flat_map(|line| {
        let mut rest = line;
        std::iter::from_fn(move || {
            while let Some(start) = rest.find(['"', '\'', '`']) {
                let quote = &rest[start..=start];
                let after = &rest[start + 1..];
                rest = after;
                if let Some(end) = after.find(quote)
                    && is_key(&after[..end])
                {
                    rest = &after[end + 1..];
                    return Some(&after[..end]);
                }
            }
            None
        })
    })
}

fn is_key(candidate: &str) -> bool {
    candidate.contains('.')
        && !candidate.starts_with('.')
        && !candidate.ends_with('.')
        && !candidate.contains("..")
        && candidate
            .chars()
            .all(|character| character.is_alphanumeric() || matches!(character, '_' | '-' | '.'))
}

fn calls(contents: &str) -> impl Iterator<Item = (&str, BTreeSet<String>)> {
    contents.match_indices('(').filter_map(move |(open, _)| {
        if !TRANSLATING_FUNCTIONS.contains(&callee(&contents[..open])) {
            return None;
        }

        let after = contents[open + 1..].trim_start();
        let quote = after.chars().next().filter(|quote| matches!(quote, '"' | '\'' | '`'))?;
        let end = after[1..].find(quote)? + 1;
        let key = &after[1..end];

        is_key(key).then(|| (key, parameters(&after[end + 1..])))
    })
}

fn callee(before: &str) -> &str {
    let name = |character: char| character.is_alphanumeric() || character == '_';
    let without_bang = before.strip_suffix('!').unwrap_or(before);
    let start = without_bang
        .char_indices()
        .rev()
        .take_while(|(_, character)| name(*character))
        .last()
        .map_or(without_bang.len(), |(index, _)| index);
    &before[start..]
}

fn parameters(arguments: &str) -> BTreeSet<String> {
    let Some(arguments) = arguments.trim_start().strip_prefix(',') else {
        return BTreeSet::new();
    };

    top_level(arguments)
        .flat_map(|argument| match argument.strip_prefix('{') {
            Some(object) => top_level(object).filter_map(|property| name(property, ':')).collect(),
            None => name(argument, '=').into_iter().collect::<Vec<_>>(),
        })
        .collect()
}

fn name(source: &str, separator: char) -> Option<String> {
    let identifier: String = source
        .chars()
        .take_while(|character| character.is_alphanumeric() || *character == '_')
        .collect();
    let rest = source[identifier.len()..].trim_start();
    let named = match rest.strip_prefix(separator) {
        Some(value) => !value.starts_with(['=', '>']),
        None => separator == ':' && rest.is_empty(),
    };

    (named && !identifier.is_empty()).then_some(identifier)
}

fn top_level(source: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0_i32;
    let mut quote = None;
    let mut start = 0;
    let mut finished = false;
    let mut characters = source.char_indices();

    std::iter::from_fn(move || {
        if finished {
            return None;
        }
        for (index, character) in characters.by_ref() {
            match (quote, character) {
                (Some(open), _) if open == character => quote = None,
                (Some(_), _) => {}
                (None, '"' | '\'' | '`') => quote = Some(character),
                (None, '(' | '[' | '{') => depth += 1,
                (None, ')' | ']' | '}') if depth == 0 => {
                    finished = true;
                    return Some(source[start..index].trim());
                }
                (None, ')' | ']' | '}') => depth -= 1,
                (None, ',') if depth == 0 => {
                    let argument = source[start..index].trim();
                    start = index + 1;
                    return Some(argument);
                }
                _ => {}
            }
        }
        finished = true;
        Some(source[start..].trim())
    })
    .filter(|argument| !argument.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_strings_that_look_like_keys_are_found() {
        let found: Vec<&str> =
            quoted(r#"<p>Don't</p> {t('nav.home')} t!("auth.failed", a = "b"); `checkout.items`; "not a key""#)
                .collect();

        assert_eq!(found, ["nav.home", "auth.failed", "checkout.items"]);
    }

    #[test]
    fn translating_calls_are_found_with_their_parameters() {
        let source = r#"
            t!("cart.empty");
            t!(
                "cart.items",
                count = items.len(),
                owner = user.name(),
            );
            trans("mail.subject");
            {t('nav.home')} {{ t("nav.greeting", name=user.name) }}
            t('checkout.total', { amount: format(total, 'USD'), currency });
            split("a.b"); get('index.html'); format!("x.y"); t(`shop.status.${status}`);
            t!("cart.check", ok = a == b);
        "#;

        let found: Vec<(&str, Vec<String>)> = calls(source)
            .map(|(key, parameters)| (key, parameters.into_iter().collect()))
            .collect();

        assert_eq!(
            found,
            [
                ("cart.empty", vec![]),
                ("cart.items", vec!["count".to_owned(), "owner".to_owned()]),
                ("mail.subject", vec![]),
                ("nav.home", vec![]),
                ("nav.greeting", vec!["name".to_owned()]),
                ("checkout.total", vec!["amount".to_owned(), "currency".to_owned()]),
                ("cart.check", vec!["ok".to_owned()]),
            ]
        );
    }
}
