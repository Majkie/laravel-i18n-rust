use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock};
use std::time::{Duration, Instant};

use laravel::config::Config;
use serde_json::Value;

use crate::config::I18nConfig;
use crate::files::{Fingerprint, LangFiles};
use crate::locale;
use crate::message::{Message, Parameters};
use crate::translation::Translation;

const RELOAD_INTERVAL: Duration = Duration::from_millis(250);

#[derive(Clone, Default)]
pub(crate) struct Translations {
    application: Option<LangFiles>,
    namespaces: Vec<(String, LangFiles)>,
    translator: Arc<OnceLock<Translator>>,
}

impl Translations {
    pub(crate) fn of(config: &mut Config) -> &mut Self {
        if config.get::<Self>().is_none() {
            config.set(Self::default());
        }
        config.section_mut::<Self>()
    }

    pub(crate) const fn set_application(&mut self, files: LangFiles) {
        self.application = Some(files);
    }

    pub(crate) const fn application(&self) -> Option<LangFiles> {
        self.application
    }

    pub(crate) fn add_namespace(&mut self, namespace: &str, files: LangFiles) {
        self.namespaces.retain(|(existing, _)| existing != namespace);
        self.namespaces.push((namespace.to_owned(), files));
    }

    pub(crate) fn boot(&self, config: &Config) -> Result<&Translator, CatalogError> {
        if let Some(translator) = self.translator.get() {
            return Ok(translator);
        }
        let translator = Translator::load(self.clone(), config.section::<I18nConfig>())?;
        Ok(self.translator.get_or_init(|| translator))
    }

    pub(crate) fn translator(&self, config: &Config) -> &Translator {
        self.boot(config)
            .unwrap_or_else(|error| panic!("the translations can't be loaded: {error}"))
    }
}

pub(crate) fn translator() -> Translator {
    let config = laravel::config();
    let Some(translations) = config.get::<Translations>() else {
        panic!("laravel-i18n isn't installed: add `I18nServiceProvider` in `with_providers`");
    };
    translations.translator(&config).clone()
}

#[derive(Clone)]
pub struct Translator {
    inner: Arc<Inner>,
}

struct Inner {
    sources: Translations,
    config: I18nConfig,
    catalog: RwLock<Arc<Catalog>>,
    reload: Option<Mutex<Reload>>,
    reported: Mutex<HashSet<Box<str>>>,
}

struct Reload {
    checked: Instant,
    fingerprint: Fingerprint,
}

impl Translator {
    fn load(sources: Translations, config: &I18nConfig) -> Result<Self, CatalogError> {
        let catalog = Catalog::load(&sources, config)?;
        let reload = sources.reloads().then(|| {
            Mutex::new(Reload {
                checked: Instant::now(),
                fingerprint: sources.fingerprint(),
            })
        });

        Ok(Self {
            inner: Arc::new(Inner {
                sources,
                config: config.clone(),
                catalog: RwLock::new(Arc::new(catalog)),
                reload,
                reported: Mutex::default(),
            }),
        })
    }

    #[must_use]
    pub fn get(&self, key: &str, parameters: &Parameters<'_>) -> Translation {
        self.get_in(&locale::current(), key, parameters)
    }

    #[must_use]
    pub fn get_in(&self, locale: &str, key: &str, parameters: &Parameters<'_>) -> Translation {
        self.lookup(locale, key, parameters)
            .unwrap_or_else(|| self.missing(locale, key, || Translation::owned(key.to_owned())))
    }

    pub(crate) fn get_static(&self, key: &'static str, parameters: &Parameters<'_>) -> Translation {
        let locale = locale::current();
        self.lookup(&locale, key, parameters)
            .unwrap_or_else(|| self.missing(&locale, key, || Translation::borrowed(key)))
    }

    #[must_use]
    pub fn has(&self, key: &str) -> bool {
        self.has_in(&locale::current(), key)
    }

    #[must_use]
    pub fn has_in(&self, locale: &str, key: &str) -> bool {
        self.catalog()
            .messages
            .get(locale)
            .is_some_and(|messages| messages.contains_key(key))
    }

    #[must_use]
    pub fn locales(&self) -> Vec<String> {
        self.catalog().locales.clone()
    }

    #[must_use]
    pub fn fallback_locale(&self) -> &str {
        &self.inner.config.fallback_locale
    }

    #[must_use]
    pub fn default_locale(&self) -> &str {
        &self.inner.config.locale
    }

    pub(crate) fn supports(&self, locale: &str) -> Option<String> {
        let catalog = self.catalog();
        let wanted = normalize(locale);
        let exact = catalog.locales.iter().find(|supported| normalize(supported) == wanted);
        let language = || {
            let primary = wanted.split('_').next().unwrap_or_default();
            catalog.locales.iter().find(|supported| normalize(supported) == primary)
        };
        exact.or_else(language).cloned()
    }

    pub(crate) fn refresh(&self) {
        let Some(reload) = &self.inner.reload else {
            return;
        };
        let mut reload = reload.lock().unwrap_or_else(PoisonError::into_inner);
        reload.checked = Instant::now();

        let fingerprint = self.inner.sources.fingerprint();
        if fingerprint == reload.fingerprint {
            return;
        }
        reload.fingerprint = fingerprint;

        match Catalog::load(&self.inner.sources, &self.inner.config) {
            Ok(catalog) => {
                *self.inner.catalog.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(catalog);
                self.inner
                    .reported
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clear();
            }
            Err(error) => tracing::error!(%error, "the translations can't be reloaded"),
        }
    }

    fn refresh_if_due(&self) {
        let due = self.inner.reload.as_ref().is_some_and(|reload| {
            reload.lock().unwrap_or_else(PoisonError::into_inner).checked.elapsed() >= RELOAD_INTERVAL
        });
        if due {
            self.refresh();
        }
    }

    fn catalog(&self) -> Arc<Catalog> {
        self.refresh_if_due();
        Arc::clone(&self.inner.catalog.read().unwrap_or_else(PoisonError::into_inner))
    }

    fn lookup(&self, locale: &str, key: &str, parameters: &Parameters<'_>) -> Option<Translation> {
        let catalog = self.catalog();
        let (locale, message) = catalog.message(locale, key)?;
        Some(message.format(locale, parameters))
    }

    fn missing(&self, locale: &str, key: &str, fallback: impl FnOnce() -> Translation) -> Translation {
        assert!(
            !self.inner.config.strict,
            "the translation key `{key}` isn't defined for `{locale}` or the fallback locale"
        );

        let first = self
            .inner
            .reported
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.into());
        if first {
            tracing::warn!(key, locale, "missing translation");
        }
        fallback()
    }
}

impl fmt::Debug for Translator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Translator")
            .field("locales", &self.catalog().locales)
            .field("fallback_locale", &self.inner.config.fallback_locale)
            .finish_non_exhaustive()
    }
}

impl Translations {
    fn sources(&self) -> impl Iterator<Item = (Option<&str>, &LangFiles)> {
        self.namespaces
            .iter()
            .map(|(namespace, files)| (Some(namespace.as_str()), files))
            .chain(self.application.iter().map(|files| (None, files)))
    }

    fn reloads(&self) -> bool {
        self.sources().any(|(_, files)| files.reloads())
    }

    fn fingerprint(&self) -> Fingerprint {
        self.sources()
            .filter(|(_, files)| files.reloads())
            .flat_map(|(_, files)| files.fingerprint())
            .collect()
    }
}

pub(crate) struct Catalog {
    fallback: String,
    locales: Vec<String>,
    messages: HashMap<String, HashMap<Box<str>, Message>>,
}

impl Catalog {
    fn load(sources: &Translations, config: &I18nConfig) -> Result<Self, CatalogError> {
        let mut messages: HashMap<String, HashMap<Box<str>, Message>> = HashMap::new();
        let mut found = BTreeSet::new();

        for (namespace, files) in sources.sources() {
            for group in Group::read(files, namespace)? {
                if namespace.is_none() && group.namespace.is_none() {
                    found.insert(group.locale.clone());
                }
                let prefix = group.prefix();
                let target = messages.entry(group.locale).or_default();
                for (key, message) in group.entries {
                    target.insert(format!("{prefix}.{key}").into_boxed_str(), Message::parse(&message));
                }
            }
        }

        let mut locales: Vec<String> = if config.locales.is_empty() {
            found.into_iter().collect()
        } else {
            config.locales.clone()
        };
        if !locales.contains(&config.fallback_locale) {
            locales.push(config.fallback_locale.clone());
        }

        Ok(Self {
            fallback: config.fallback_locale.clone(),
            locales,
            messages,
        })
    }

    fn message<'a>(&'a self, locale: &'a str, key: &str) -> Option<(&'a str, &'a Message)> {
        let find = |locale: &'a str| {
            self.messages
                .get(locale)
                .and_then(|messages| messages.get(key))
                .map(|message| (locale, message))
        };
        find(locale).or_else(|| find(&self.fallback))
    }
}

pub(crate) struct Group {
    pub(crate) locale: String,
    pub(crate) namespace: Option<String>,
    pub(crate) name: String,
    pub(crate) entries: Vec<(String, String)>,
}

impl Group {
    pub(crate) fn read(files: &LangFiles, namespace: Option<&str>) -> Result<Vec<Self>, CatalogError> {
        let error = |path: &str, reason: String| CatalogError {
            path: files.directory().join(path).display().to_string(),
            reason,
        };

        let mut groups = Vec::new();
        for (path, bytes) in files.read().map_err(|io| error("", io.to_string()))? {
            let Some((locale, group_namespace, name)) = locate(&path, namespace) else {
                continue;
            };
            let value: Value =
                serde_json::from_slice(&bytes).map_err(|json| error(&path, format!("isn't valid JSON: {json}")))?;
            let mut entries = Vec::new();
            flatten("", &value, &mut entries).map_err(|key| error(&path, format!("`{key}` isn't a string")))?;

            groups.push(Self {
                locale,
                namespace: group_namespace,
                name,
                entries,
            });
        }
        Ok(groups)
    }

    pub(crate) fn prefix(&self) -> String {
        match &self.namespace {
            Some(namespace) => format!("{namespace}::{}", self.name),
            None => self.name.clone(),
        }
    }
}

fn locate(path: &str, namespace: Option<&str>) -> Option<(String, Option<String>, String)> {
    let segments: Vec<&str> = path.split('/').collect();
    let group = |file: &str| file.strip_suffix(".json").map(str::to_owned);

    match (namespace, segments.as_slice()) {
        (Some(namespace), [locale, file]) => Some(((*locale).to_owned(), Some(namespace.to_owned()), group(file)?)),
        (None, ["vendor", namespace, locale, file]) => {
            Some(((*locale).to_owned(), Some((*namespace).to_owned()), group(file)?))
        }
        (None, [locale, file]) if *locale != "vendor" => Some(((*locale).to_owned(), None, group(file)?)),
        _ => None,
    }
}

fn flatten(prefix: &str, value: &Value, entries: &mut Vec<(String, String)>) -> Result<(), String> {
    let key = |name: &str| {
        if prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{prefix}.{name}")
        }
    };

    match value {
        Value::Object(children) => children
            .iter()
            .try_for_each(|(name, child)| flatten(&key(name), child, entries)),
        Value::String(message) if !prefix.is_empty() => {
            entries.push((prefix.to_owned(), message.clone()));
            Ok(())
        }
        _ => Err(if prefix.is_empty() {
            "(root)".to_owned()
        } else {
            prefix.to_owned()
        }),
    }
}

fn normalize(locale: &str) -> String {
    locale.replace('-', "_").to_ascii_lowercase()
}

#[derive(Debug)]
pub struct CatalogError {
    path: String,
    reason: String,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` {}", self.path, self.reason)
    }
}

impl std::error::Error for CatalogError {}
