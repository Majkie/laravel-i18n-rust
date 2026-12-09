use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::Arc;

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::config::I18nConfig;

pub(crate) const CONTEXT_KEY: &str = "locale";

const INLINE: usize = 22;

tokio::task_local! {
    static OVERRIDE: Locale;
}

#[derive(Clone)]
pub struct Locale(Repr);

#[derive(Clone)]
enum Repr {
    Inline { bytes: [u8; INLINE], length: u8 },
    Heap(Arc<str>),
}

impl Locale {
    #[must_use]
    pub fn new(locale: &str) -> Self {
        if locale.len() <= INLINE {
            let mut bytes = [0; INLINE];
            bytes[..locale.len()].copy_from_slice(locale.as_bytes());
            #[allow(clippy::cast_possible_truncation)]
            let length = locale.len() as u8;
            Self(Repr::Inline { bytes, length })
        } else {
            Self(Repr::Heap(Arc::from(locale)))
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Inline { bytes, length } => {
                std::str::from_utf8(&bytes[..usize::from(*length)]).expect("a locale is built from a `str`")
            }
            Repr::Heap(locale) => locale,
        }
    }
}

#[must_use]
pub fn locale() -> Locale {
    current()
}

pub fn set_locale(locale: &str) {
    laravel::context::add(CONTEXT_KEY, locale);
}

pub async fn with_locale<F: Future>(locale: impl Into<Locale>, future: F) -> F::Output {
    OVERRIDE.scope(locale.into(), future).await
}

pub(crate) fn current() -> Locale {
    OVERRIDE
        .try_with(Clone::clone)
        .ok()
        .or_else(|| laravel::context::get::<Locale>(CONTEXT_KEY))
        .unwrap_or_else(|| Locale::new(&laravel::config().section::<I18nConfig>().locale))
}

impl Deref for Locale {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Locale {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<&str> for Locale {
    fn from(locale: &str) -> Self {
        Self::new(locale)
    }
}

impl From<String> for Locale {
    fn from(locale: String) -> Self {
        Self::new(&locale)
    }
}

impl From<&String> for Locale {
    fn from(locale: &String) -> Self {
        Self::new(locale)
    }
}

impl From<Locale> for String {
    fn from(locale: Locale) -> Self {
        locale.as_str().to_owned()
    }
}

impl PartialEq for Locale {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Locale {}

impl PartialEq<str> for Locale {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for Locale {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl Hash for Locale {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl fmt::Display for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for Locale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl Serialize for Locale {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Locale {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LocaleVisitor;

        impl Visitor<'_> for LocaleVisitor {
            type Value = Locale;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a locale such as `en` or `pt_BR`")
            }

            fn visit_str<E: de::Error>(self, locale: &str) -> Result<Locale, E> {
                Ok(Locale::new(locale))
            }
        }

        deserializer.deserialize_str(LocaleVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_and_long_locales_round_trip() {
        for code in ["cs", "zh_Hant_TW", "x-private-use-subtag-that-is-long"] {
            let locale = Locale::new(code);
            assert_eq!(locale, code);
            let json = serde_json::to_value(&locale).unwrap();
            assert_eq!(Locale::deserialize(&json).unwrap(), code);
        }
    }
}
