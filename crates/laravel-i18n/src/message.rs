use std::collections::BTreeSet;
use std::fmt::{Display, Write as _};
use std::sync::Arc;

use crate::plural;
use crate::translation::Translation;

pub type Parameters<'a> = [(&'a str, &'a dyn Display)];

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Message {
    Text(Arc<str>),
    Template(Template),
    Plural(Plural),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Plural {
    whole: Template,
    forms: Vec<Form>,
}

#[derive(Debug, Clone, PartialEq)]
struct Form {
    range: Option<Range>,
    template: Template,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Range {
    from: Option<f64>,
    to: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Template(Vec<Segment>);

#[derive(Debug, Clone, PartialEq)]
enum Segment {
    Text(Box<str>),
    Placeholder(Placeholder),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Placeholder {
    pub(crate) name: Box<str>,
    casing: Casing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Casing {
    AsGiven,
    Capitalized,
    Upper,
}

impl Message {
    pub(crate) fn parse(source: &str) -> Self {
        if source.contains('|') {
            return Self::Plural(Plural {
                whole: Template::parse(source),
                forms: source.split('|').map(Form::parse).collect(),
            });
        }

        let template = Template::parse(source);
        if template.has_placeholders() {
            Self::Template(template)
        } else {
            Self::Text(Arc::from(source))
        }
    }

    pub(crate) fn placeholders(&self) -> BTreeSet<&str> {
        let template = match self {
            Self::Text(_) => return BTreeSet::new(),
            Self::Template(template) | Self::Plural(Plural { whole: template, .. }) => template,
        };
        template.placeholders().map(|placeholder| &*placeholder.name).collect()
    }

    pub(crate) const fn is_plural(&self) -> bool {
        matches!(self, Self::Plural(_))
    }

    pub(crate) fn positional_forms(&self) -> Option<usize> {
        match self {
            Self::Plural(plural) if plural.forms.iter().any(|form| form.range.is_some()) => None,
            Self::Plural(plural) => Some(plural.forms.len()),
            Self::Text(_) | Self::Template(_) => Some(1),
        }
    }

    pub(crate) fn format(&self, locale: &str, parameters: &Parameters<'_>) -> Translation {
        match self {
            Self::Text(text) => Translation::shared(Arc::clone(text)),
            Self::Template(template) => Translation::owned(template.render(parameters)),
            Self::Plural(plural) => Translation::owned(plural.render(locale, parameters)),
        }
    }
}

impl Plural {
    fn render(&self, locale: &str, parameters: &Parameters<'_>) -> String {
        let Some(count) = count(parameters) else {
            return self.whole.render(parameters);
        };

        let explicit = self
            .forms
            .iter()
            .find(|form| form.range.is_some_and(|range| range.contains(count)));
        let form = explicit.unwrap_or_else(|| {
            let index = plural::index(locale, count);
            self.forms.get(index).unwrap_or(&self.forms[0])
        });

        form.template.render(parameters)
    }
}

impl Form {
    fn parse(source: &str) -> Self {
        let source = source.trim();
        match condition(source) {
            Some((condition, rest)) => Self {
                range: Range::parse(condition),
                template: Template::parse(rest.trim()),
            },
            None => Self {
                range: None,
                template: Template::parse(source),
            },
        }
    }
}

fn condition(source: &str) -> Option<(&str, &str)> {
    let close = match source.as_bytes().first()? {
        b'{' | b'[' => source[1..].find(['}', ']', '{', '['])? + 1,
        _ => return None,
    };
    matches!(source.as_bytes()[close], b'}' | b']').then(|| (&source[1..close], &source[close + 1..]))
}

impl Range {
    fn parse(condition: &str) -> Option<Self> {
        let bound = |value: &str| -> Option<Option<f64>> {
            match value.trim() {
                "*" => Some(None),
                number => number.parse().ok().map(Some),
            }
        };

        match condition.split_once(',') {
            Some((from, to)) => Some(Self {
                from: bound(from)?,
                to: bound(to)?,
            }),
            None => {
                let exact = condition.trim().parse().ok()?;
                Some(Self {
                    from: Some(exact),
                    to: Some(exact),
                })
            }
        }
    }

    fn contains(self, number: f64) -> bool {
        self.from.is_none_or(|from| number >= from) && self.to.is_none_or(|to| number <= to)
    }
}

impl Template {
    fn parse(source: &str) -> Self {
        let mut segments = Vec::new();
        let mut text = String::new();
        let mut rest = source;

        while let Some(colon) = rest.find(':') {
            let after = &rest[colon + 1..];
            let length = placeholder_length(after);
            if length == 0 {
                text.push_str(&rest[..=colon]);
                rest = after;
                continue;
            }

            text.push_str(&rest[..colon]);
            if !text.is_empty() {
                segments.push(Segment::Text(std::mem::take(&mut text).into_boxed_str()));
            }
            segments.push(Segment::Placeholder(Placeholder::parse(&after[..length])));
            rest = &after[length..];
        }

        text.push_str(rest);
        if !text.is_empty() {
            segments.push(Segment::Text(text.into_boxed_str()));
        }

        Self(segments)
    }

    fn has_placeholders(&self) -> bool {
        self.placeholders().next().is_some()
    }

    fn placeholders(&self) -> impl Iterator<Item = &Placeholder> {
        self.0.iter().filter_map(|segment| match segment {
            Segment::Placeholder(placeholder) => Some(placeholder),
            Segment::Text(_) => None,
        })
    }

    fn render(&self, parameters: &Parameters<'_>) -> String {
        let mut output = String::new();
        for segment in &self.0 {
            match segment {
                Segment::Text(text) => output.push_str(text),
                Segment::Placeholder(placeholder) => placeholder.render(parameters, &mut output),
            }
        }
        output
    }
}

fn placeholder_length(source: &str) -> usize {
    let bytes = source.as_bytes();
    if !bytes
        .first()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
    {
        return 0;
    }
    bytes
        .iter()
        .position(|byte| !(byte.is_ascii_alphanumeric() || *byte == b'_'))
        .unwrap_or(bytes.len())
}

impl Placeholder {
    fn parse(token: &str) -> Self {
        let has_lowercase = token.bytes().any(|byte| byte.is_ascii_lowercase());
        let starts_uppercase = token.as_bytes()[0].is_ascii_uppercase();

        if !has_lowercase && token.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Self {
                name: token.to_ascii_lowercase().into_boxed_str(),
                casing: Casing::Upper,
            }
        } else if starts_uppercase {
            let mut name = token.to_owned();
            name[..1].make_ascii_lowercase();
            Self {
                name: name.into_boxed_str(),
                casing: Casing::Capitalized,
            }
        } else {
            Self {
                name: token.into(),
                casing: Casing::AsGiven,
            }
        }
    }

    fn render(&self, parameters: &Parameters<'_>, output: &mut String) {
        let Some((_, value)) = parameters.iter().find(|(name, _)| **name == *self.name) else {
            output.push(':');
            output.push_str(&self.token());
            return;
        };

        match self.casing {
            Casing::AsGiven => {
                let _ = write!(output, "{value}");
            }
            Casing::Capitalized => {
                let value = value.to_string();
                let mut characters = value.chars();
                if let Some(first) = characters.next() {
                    output.extend(first.to_uppercase());
                    output.push_str(characters.as_str());
                }
            }
            Casing::Upper => output.push_str(&value.to_string().to_uppercase()),
        }
    }

    fn token(&self) -> String {
        match self.casing {
            Casing::AsGiven => self.name.to_string(),
            Casing::Upper => self.name.to_ascii_uppercase(),
            Casing::Capitalized => {
                let mut token = self.name.to_string();
                token[..1].make_ascii_uppercase();
                token
            }
        }
    }
}

fn count(parameters: &Parameters<'_>) -> Option<f64> {
    parameters
        .iter()
        .find(|(name, _)| *name == "count")
        .and_then(|(_, value)| value.to_string().trim().parse().ok())
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::Value;

    use super::*;

    #[derive(Deserialize)]
    struct Case {
        description: String,
        locale: String,
        message: String,
        parameters: serde_json::Map<String, Value>,
        expected: String,
    }

    #[test]
    fn the_shared_fixtures_pass() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("../fixtures/messages.json")).unwrap();

        for case in cases {
            let values: Vec<(&str, String)> = case
                .parameters
                .iter()
                .map(|(name, value)| match value {
                    Value::String(text) => (name.as_str(), text.clone()),
                    other => (name.as_str(), other.to_string()),
                })
                .collect();
            let parameters: Vec<(&str, &dyn Display)> = values
                .iter()
                .map(|(name, value)| (*name, value as &dyn Display))
                .collect();

            let output = Message::parse(&case.message).format(&case.locale, &parameters);

            assert_eq!(&*output, case.expected, "{}", case.description);
        }
    }

    #[test]
    fn placeholders_are_named_without_casing() {
        let message = Message::parse(":Name has :count|:NAME has many");

        assert_eq!(
            message.placeholders().into_iter().collect::<Vec<_>>(),
            ["count", "name"]
        );
        assert!(message.is_plural());
        assert_eq!(message.positional_forms(), Some(2));
    }

    #[test]
    fn explicit_ranges_have_no_positional_forms() {
        assert_eq!(Message::parse("{0} None|[1,*] Some").positional_forms(), None);
        assert_eq!(Message::parse("Plain").positional_forms(), Some(1));
    }

    #[test]
    fn messages_without_placeholders_share_their_text() {
        let message = Message::parse("Welcome back");
        let first = message.format("en", &[]);
        let second = message.format("en", &[]);

        assert!(std::ptr::eq(first.as_ptr(), second.as_ptr()));
    }
}
