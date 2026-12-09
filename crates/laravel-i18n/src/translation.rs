use std::borrow::{Borrow, Cow};
use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use serde::{Serialize, Serializer};

#[derive(Clone)]
pub struct Translation(Repr);

#[derive(Clone)]
enum Repr {
    Static(&'static str),
    Shared(Arc<str>),
    Owned(String),
}

impl Translation {
    pub(crate) const fn borrowed(text: &'static str) -> Self {
        Self(Repr::Static(text))
    }

    pub(crate) const fn shared(text: Arc<str>) -> Self {
        Self(Repr::Shared(text))
    }

    pub(crate) const fn owned(text: String) -> Self {
        Self(Repr::Owned(text))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Static(text) => text,
            Repr::Shared(text) => text,
            Repr::Owned(text) => text,
        }
    }

    #[must_use]
    pub fn into_string(self) -> String {
        match self.0 {
            Repr::Static(text) => text.to_owned(),
            Repr::Shared(text) => text.as_ref().to_owned(),
            Repr::Owned(text) => text,
        }
    }
}

impl Deref for Translation {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Translation {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for Translation {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Translation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Debug for Translation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl PartialEq for Translation {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for Translation {}

impl PartialEq<str> for Translation {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for Translation {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<String> for Translation {
    fn eq(&self, other: &String) -> bool {
        self.as_str() == other
    }
}

impl From<Translation> for String {
    fn from(translation: Translation) -> Self {
        translation.into_string()
    }
}

impl From<Translation> for Cow<'static, str> {
    fn from(translation: Translation) -> Self {
        match translation.0 {
            Repr::Static(text) => Cow::Borrowed(text),
            Repr::Shared(text) => Cow::Owned(text.as_ref().to_owned()),
            Repr::Owned(text) => Cow::Owned(text),
        }
    }
}

impl Serialize for Translation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
