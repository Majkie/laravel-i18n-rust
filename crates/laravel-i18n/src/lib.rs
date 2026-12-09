mod catalog;
mod config;
mod console;
mod files;
#[cfg(feature = "inertia")]
pub mod inertia;
mod locale;
mod message;
mod middleware;
mod plural;
mod provider;
pub mod switcher;
mod translation;
#[cfg(feature = "minijinja")]
mod view;

use laravel::config::Config;

pub use catalog::{CatalogError, Translator};
pub use config::I18nConfig;
pub use files::LangFiles;
pub use laravel_i18n_macros::{embed, t};
pub use locale::{Locale, locale, set_locale, with_locale};
pub use message::Parameters;
pub use middleware::{HasLocalePreference, Resolver, SetLocale};
pub use provider::I18nServiceProvider;
pub use translation::Translation;

#[must_use]
pub fn trans(key: &str) -> Translation {
    trans_with(key, &[])
}

#[must_use]
pub fn trans_with(key: &str, parameters: &Parameters<'_>) -> Translation {
    catalog::translator().get(key, parameters)
}

pub fn namespace(config: &mut Config, namespace: &str, files: LangFiles) {
    catalog::Translations::of(config).add_namespace(namespace, files);
}

#[doc(hidden)]
pub mod __private {
    use crate::message::Parameters;
    use crate::translation::Translation;

    #[must_use]
    pub fn translate(key: &'static str, parameters: &Parameters<'_>) -> Translation {
        crate::catalog::translator().get_static(key, parameters)
    }
}
