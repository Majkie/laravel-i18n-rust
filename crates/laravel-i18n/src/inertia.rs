use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::catalog;
use crate::locale;

#[derive(Debug, Clone, Serialize)]
pub struct Shared {
    pub locale: String,
    pub fallback: String,
    pub available: Vec<String>,
}

#[must_use]
pub fn shared() -> Shared {
    let translator = catalog::translator();
    Shared {
        locale: locale::current().to_string(),
        fallback: translator.fallback_locale().to_owned(),
        available: translator.locales(),
    }
}

#[derive(Debug, Default, Deserialize)]
struct Manifest {
    #[serde(default)]
    shared: Vec<String>,
    #[serde(default)]
    pages: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    chunks: BTreeMap<String, BTreeMap<String, String>>,
}

impl Manifest {
    fn read(path: &Path) -> Option<Self> {
        let contents = std::fs::read(path).ok()?;
        serde_json::from_slice(&contents)
            .inspect_err(
                |error| tracing::warn!(path = %path.display(), %error, "the i18n build manifest can't be read"),
            )
            .ok()
    }

    fn files(&self, component: &str, locale: &str) -> Vec<&str> {
        let Some(chunks) = self.chunks.get(locale) else {
            return Vec::new();
        };
        let page = self.pages.get(component).into_iter().flatten();
        let mut files: Vec<&str> = self
            .shared
            .iter()
            .chain(page)
            .filter_map(|group| chunks.get(group).map(String::as_str))
            .collect();
        files.sort_unstable();
        files.dedup();
        files
    }
}

#[must_use]
pub fn preload_links(component: &str) -> String {
    static CACHED: OnceLock<Option<Manifest>> = OnceLock::new();

    let config = laravel::config();
    if config.app.public_path("hot").exists() {
        return String::new();
    }

    let path = config.app.public_path("build/i18n.json");
    let fresh;
    let manifest = if config.app.debug {
        fresh = Manifest::read(&path);
        fresh.as_ref()
    } else {
        CACHED.get_or_init(|| Manifest::read(&path)).as_ref()
    };
    let Some(manifest) = manifest else {
        return String::new();
    };

    manifest
        .files(component, &locale::current())
        .into_iter()
        .map(|file| format!(r#"<link rel="modulepreload" href="/build/{}">"#, escape(file)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;")
}
