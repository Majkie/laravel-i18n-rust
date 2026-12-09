use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::catalog::{Group, Translations};
use crate::config::I18nConfig;
use crate::message::Message;

pub(crate) type Strings = BTreeMap<String, String>;

pub(crate) struct Tree {
    pub(crate) directory: PathBuf,
    pub(crate) fallback: String,
    pub(crate) locales: Vec<String>,
    groups: BTreeMap<String, BTreeMap<String, Strings>>,
}

fn locale_directories(directory: &Path) -> laravel::Result<Vec<String>> {
    let mut locales = Vec::new();
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() && name != "vendor" && !name.starts_with('.') {
            locales.push(name);
        }
    }
    Ok(locales)
}

impl Tree {
    pub(crate) fn load() -> laravel::Result<Self> {
        let config = laravel::config();
        let settings = config.section::<I18nConfig>();
        let files = config
            .get::<Translations>()
            .and_then(Translations::application)
            .ok_or_else(|| {
                laravel::Error::msg("laravel-i18n isn't installed: add `I18nServiceProvider` in `with_providers`")
            })?
            .on_disk();

        let mut groups: BTreeMap<String, BTreeMap<String, Strings>> = BTreeMap::new();
        for group in Group::read(&files, None)?
            .into_iter()
            .filter(|group| group.namespace.is_none())
        {
            groups
                .entry(group.locale)
                .or_default()
                .insert(group.name, group.entries.into_iter().collect());
        }

        let mut locales: Vec<String> = if settings.locales.is_empty() {
            locale_directories(files.directory())?
        } else {
            settings.locales.clone()
        };
        if !locales.contains(&settings.fallback_locale) {
            locales.push(settings.fallback_locale.clone());
        }
        locales.sort();

        Ok(Self {
            directory: files.directory().to_path_buf(),
            fallback: settings.fallback_locale.clone(),
            locales,
            groups,
        })
    }

    pub(crate) fn reference(&self) -> impl Iterator<Item = (&str, &Strings)> {
        self.groups(&self.fallback)
    }

    pub(crate) fn groups(&self, locale: &str) -> impl Iterator<Item = (&str, &Strings)> {
        self.groups
            .get(locale)
            .into_iter()
            .flatten()
            .map(|(name, strings)| (name.as_str(), strings))
    }

    pub(crate) fn message(&self, locale: &str, group: &str, key: &str) -> Option<Message> {
        self.groups
            .get(locale)?
            .get(group)?
            .get(key)
            .map(|source| Message::parse(source))
    }

    pub(crate) fn has(&self, locale: &str, group: &str, key: &str) -> bool {
        self.groups
            .get(locale)
            .and_then(|groups| groups.get(group))
            .is_some_and(|strings| strings.contains_key(key))
    }

    pub(crate) fn file(&self, locale: &str, group: &str) -> PathBuf {
        self.directory.join(locale).join(format!("{group}.json"))
    }

    pub(crate) fn relative<'a>(&self, path: &'a Path) -> &'a Path {
        let base = laravel::config().app.base_path.clone();
        path.strip_prefix(&base).unwrap_or(path)
    }
}
