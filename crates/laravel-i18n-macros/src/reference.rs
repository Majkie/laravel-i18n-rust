use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;

pub(crate) struct Reference {
    pub(crate) locale: String,
    pub(crate) directory: PathBuf,
    messages: HashMap<String, Entry>,
}

pub(crate) struct Entry {
    pub(crate) placeholders: BTreeSet<String>,
    pub(crate) plural: bool,
}

impl Reference {
    pub(crate) fn get(&self, key: &str) -> Option<&Entry> {
        self.messages.get(key)
    }

    pub(crate) fn has_group(&self, group: &str) -> bool {
        self.directory
            .join(&self.locale)
            .join(format!("{group}.json"))
            .is_file()
    }
}

type Loaded = Result<Arc<Reference>, String>;
type Fingerprint = Vec<(PathBuf, Option<SystemTime>, u64)>;

const REVALIDATE_AFTER: Duration = Duration::from_secs(1);

struct Cached {
    loaded: Loaded,
    fingerprint: Fingerprint,
    checked: Instant,
}

pub(crate) fn load() -> Loaded {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| "`CARGO_MANIFEST_DIR` isn't set".to_owned())?;
    load_at(PathBuf::from(manifest), REVALIDATE_AFTER)
}

fn load_at(root: PathBuf, revalidate_after: Duration) -> Loaded {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Cached>>> = OnceLock::new();

    let mut cache = CACHE
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());

    if let Some(cached) = cache.get_mut(&root) {
        if cached.checked.elapsed() < revalidate_after {
            return cached.loaded.clone();
        }
        cached.checked = Instant::now();
        if fingerprint(&root) == cached.fingerprint {
            return cached.loaded.clone();
        }
    }

    let cached = Cached {
        fingerprint: fingerprint(&root),
        loaded: read(&root).map(Arc::new),
        checked: Instant::now(),
    };
    let loaded = cached.loaded.clone();
    cache.insert(root, cached);
    loaded
}

fn fingerprint(root: &Path) -> Fingerprint {
    let directory = root.join("lang").join(fallback_locale(root));
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return Vec::new();
    };

    let mut fingerprint: Fingerprint = entries
        .filter_map(Result::ok)
        .map(|entry| {
            let metadata = entry.metadata().ok();
            let modified = metadata.as_ref().and_then(|metadata| metadata.modified().ok());
            (entry.path(), modified, metadata.map_or(0, |metadata| metadata.len()))
        })
        .collect();
    fingerprint.sort();
    fingerprint
}

fn read(root: &Path) -> Result<Reference, String> {
    let directory = root.join("lang");
    let locale = fallback_locale(root);
    let locale_directory = directory.join(&locale);
    let entries = std::fs::read_dir(&locale_directory).map_err(|error| {
        format!(
            "the fallback locale directory `{}` can't be read: {error}",
            locale_directory.display()
        )
    })?;

    let mut messages = HashMap::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        let Some(group) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.strip_suffix(".json"))
        else {
            continue;
        };
        if group.starts_with('.') {
            continue;
        }

        let source =
            std::fs::read_to_string(&path).map_err(|error| format!("`{}` can't be read: {error}", path.display()))?;
        let value: Value =
            serde_json::from_str(&source).map_err(|error| format!("`{}` isn't valid JSON: {error}", path.display()))?;
        flatten(group, &value, &mut messages)
            .map_err(|key| format!("`{key}` in `{}` isn't a string", path.display()))?;
    }

    Ok(Reference {
        locale,
        directory,
        messages,
    })
}

fn flatten(prefix: &str, value: &Value, messages: &mut HashMap<String, Entry>) -> Result<(), String> {
    match value {
        Value::Object(entries) => entries
            .iter()
            .try_for_each(|(key, value)| flatten(&format!("{prefix}.{key}"), value, messages)),
        Value::String(message) => {
            messages.insert(prefix.to_owned(), Entry::parse(message));
            Ok(())
        }
        _ => Err(prefix.to_owned()),
    }
}

impl Entry {
    fn parse(message: &str) -> Self {
        Self {
            placeholders: placeholders(message),
            plural: message.contains('|'),
        }
    }
}

fn placeholders(message: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = message;
    while let Some(colon) = rest.find(':') {
        rest = &rest[colon + 1..];
        let length = rest
            .bytes()
            .position(|byte| !(byte.is_ascii_alphanumeric() || byte == b'_'))
            .unwrap_or(rest.len());
        let token = &rest[..length];
        if token.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_') {
            names.insert(name(token));
            rest = &rest[length..];
        }
    }
    names
}

fn name(token: &str) -> String {
    let has_lowercase = token.bytes().any(|byte| byte.is_ascii_lowercase());
    if !has_lowercase && token.bytes().any(|byte| byte.is_ascii_uppercase()) {
        return token.to_ascii_lowercase();
    }
    let mut name = token.to_owned();
    name[..1].make_ascii_lowercase();
    name
}

fn fallback_locale(root: &Path) -> String {
    const VARIABLE: &str = "APP_FALLBACK_LOCALE";

    if let Ok(locale) = std::env::var(VARIABLE) {
        return locale;
    }

    std::fs::read_to_string(root.join(".env"))
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                let (name, value) = line.trim().split_once('=')?;
                (name.trim() == VARIABLE).then(|| value.trim().trim_matches(['"', '\'']).to_owned())
            })
        })
        .filter(|locale| !locale.is_empty())
        .unwrap_or_else(|| "en".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholders_are_named_in_lowercase() {
        let names: Vec<String> = placeholders(":Name and :NAME and :count, at 10:30 or a:b_c")
            .into_iter()
            .collect();

        assert_eq!(names, ["b_c", "count", "name"]);
    }

    #[test]
    fn an_edited_catalog_is_read_again() {
        let root = std::env::temp_dir().join(format!("laravel-i18n-reference-{}", std::process::id()));
        let file = root.join("lang/en/shop.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, r#"{"title": "Shop"}"#).unwrap();

        let first = load_at(root.clone(), Duration::ZERO).unwrap();
        std::fs::write(&file, r#"{"title": "Shop", "greeting": "Hello, :name"}"#).unwrap();
        let second = load_at(root.clone(), Duration::ZERO).unwrap();
        std::fs::remove_dir_all(&root).unwrap();

        assert!(first.get("shop.greeting").is_none());
        assert!(
            second
                .get("shop.greeting")
                .is_some_and(|entry| entry.placeholders.contains("name"))
        );
    }

    #[test]
    fn mixed_case_placeholders_keep_their_inner_casing() {
        assert_eq!(name("firstName"), "firstName");
        assert_eq!(name("FirstName"), "firstName");
        assert_eq!(name("ID"), "id");
    }
}
