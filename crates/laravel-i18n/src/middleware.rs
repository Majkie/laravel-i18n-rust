use std::borrow::Cow;
use std::pin::Pin;

use laravel::auth::Authenticatable;
use laravel::http::{HeaderValue, Middleware, Next, Request, Response, header};

use crate::catalog::{self, Translator};
use crate::locale::{self, Locale};

pub const SESSION_KEY: &str = "locale";
pub const COOKIE_NAME: &str = "locale";
pub const ROUTE_PARAMETER: &str = "locale";

pub trait HasLocalePreference {
    fn preferred_locale(&self) -> Option<String>;
}

type UserLocale = for<'a> fn(&'a Request) -> Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>>;

#[derive(Clone)]
pub struct Resolver(Source);

#[derive(Clone)]
enum Source {
    RouteParameter(Cow<'static, str>),
    PathPrefix,
    Session(Cow<'static, str>),
    Cookie(Cow<'static, str>),
    User(UserLocale),
    AcceptLanguage,
}

impl Resolver {
    #[must_use]
    pub fn route_parameter(name: impl Into<Cow<'static, str>>) -> Self {
        Self(Source::RouteParameter(name.into()))
    }

    #[must_use]
    pub const fn path_prefix() -> Self {
        Self(Source::PathPrefix)
    }

    #[must_use]
    pub fn session(key: impl Into<Cow<'static, str>>) -> Self {
        Self(Source::Session(key.into()))
    }

    #[must_use]
    pub fn cookie(name: impl Into<Cow<'static, str>>) -> Self {
        Self(Source::Cookie(name.into()))
    }

    #[must_use]
    pub fn user<U: Authenticatable + HasLocalePreference>() -> Self {
        Self(Source::User(|request| {
            Box::pin(async move {
                request
                    .user::<U>()
                    .await
                    .ok()
                    .flatten()
                    .and_then(|user| user.preferred_locale())
            })
        }))
    }

    #[must_use]
    pub const fn accept_language() -> Self {
        Self(Source::AcceptLanguage)
    }

    async fn resolve(&self, request: &Request, translator: &Translator) -> Option<String> {
        match &self.0 {
            Source::RouteParameter(name) => request.route(name).and_then(|locale| translator.supports(locale)),
            Source::PathPrefix => request
                .path()
                .trim_start_matches('/')
                .split('/')
                .next()
                .and_then(|segment| exact(translator, segment)),
            Source::Session(key) => request
                .session()
                .ok()
                .and_then(|session| session.get::<String>(key))
                .and_then(|locale| translator.supports(&locale)),
            Source::Cookie(name) => request.cookie(name).and_then(|locale| translator.supports(&locale)),
            Source::User(preference) => preference(request)
                .await
                .and_then(|locale| translator.supports(&locale)),
            Source::AcceptLanguage => request
                .header(header::ACCEPT_LANGUAGE)
                .and_then(|header| negotiate(translator, header)),
        }
    }

    const fn reads_accept_language(&self) -> bool {
        matches!(self.0, Source::AcceptLanguage)
    }
}

fn exact(translator: &Translator, segment: &str) -> Option<String> {
    translator
        .supports(segment)
        .filter(|locale| locale.eq_ignore_ascii_case(segment))
}

fn negotiate(translator: &Translator, header: &str) -> Option<String> {
    let mut ranges: Vec<(&str, f32)> = header
        .split(',')
        .filter_map(|range| {
            let mut parts = range.split(';');
            let tag = parts.next()?.trim();
            let quality = parts
                .find_map(|parameter| parameter.trim().strip_prefix("q="))
                .map_or(Some(1.0), |quality| quality.trim().parse().ok())?;
            (!tag.is_empty() && tag != "*" && quality > 0.0).then_some((tag, quality))
        })
        .collect();
    ranges.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranges.into_iter().find_map(|(tag, _)| translator.supports(tag))
}

#[derive(Clone)]
pub struct SetLocale {
    resolvers: Vec<Resolver>,
}

impl SetLocale {
    #[must_use]
    pub fn new() -> Self {
        Self::using([
            Resolver::route_parameter(ROUTE_PARAMETER),
            Resolver::session(SESSION_KEY),
            Resolver::cookie(COOKIE_NAME),
            Resolver::accept_language(),
        ])
    }

    #[must_use]
    pub fn using(resolvers: impl IntoIterator<Item = Resolver>) -> Self {
        Self {
            resolvers: resolvers.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn user<U: Authenticatable + HasLocalePreference>(mut self) -> Self {
        let position = self
            .resolvers
            .iter()
            .position(Resolver::reads_accept_language)
            .unwrap_or(self.resolvers.len());
        self.resolvers.insert(position, Resolver::user::<U>());
        self
    }
}

impl Default for SetLocale {
    fn default() -> Self {
        Self::new()
    }
}

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let translator = catalog::translator();
        translator.refresh();

        let mut negotiated = false;
        let mut resolved = None;
        for resolver in &self.resolvers {
            if let Some(locale) = resolver.resolve(&request, &translator).await {
                negotiated = resolver.reads_accept_language();
                resolved = Some(locale);
                break;
            }
            negotiated |= resolver.reads_accept_language();
        }

        let locale = resolved.map_or_else(|| Locale::new(translator.default_locale()), Locale::from);
        locale::set_locale(&locale);

        let mut response = next.run(request).await;

        if let Ok(value) = HeaderValue::from_str(&locale::current()) {
            response.headers_mut().insert(header::CONTENT_LANGUAGE, value);
        }
        if negotiated {
            response
                .headers_mut()
                .append(header::VARY, HeaderValue::from_static("Accept-Language"));
        }

        Ok(response)
    }
}
