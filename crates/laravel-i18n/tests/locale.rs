mod common;

use laravel::auth::Authenticatable;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use laravel_i18n::{HasLocalePreference, Resolver, SetLocale, locale};
use serde_json::json;

#[derive(Clone)]
struct Member {
    id: u64,
    locale: Option<String>,
}

impl Authenticatable for Member {
    type Id = u64;

    fn auth_id(&self) -> u64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl HasLocalePreference for Member {
    fn preferred_locale(&self) -> Option<String> {
        self.locale.clone()
    }
}

fn member(locale: &str) -> Member {
    Member {
        id: 1,
        locale: Some(locale.to_owned()),
    }
}

fn create() -> Application {
    common::configure()
        .with_middleware(|middleware, _| {
            middleware.replace(SetLocale::new().user::<Member>());
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/page", async || locale().to_string());
                route.get("/{locale}/page", async || locale().to_string());
            });
        })
        .create()
}

fn prefixed() -> Application {
    common::configure()
        .with_middleware(|middleware, _| {
            middleware.replace(SetLocale::using([Resolver::path_prefix(), Resolver::accept_language()]));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/{section}/about", async || locale().to_string());
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn the_route_parameter_comes_first(app: Application) {
    app.get("/cs/page")
        .with_session(json!({ "locale": "de" }))
        .cookie("locale", "sk")
        .acting_as(&member("de"))
        .header("accept-language", "sk")
        .await
        .assert_see("cs");
}

#[laravel::test(app = create)]
async fn the_session_comes_before_the_cookie(app: Application) {
    app.get("/page")
        .with_session(json!({ "locale": "de" }))
        .cookie("locale", "sk")
        .acting_as(&member("cs"))
        .header("accept-language", "sk")
        .await
        .assert_see("de");
}

#[laravel::test(app = create)]
async fn the_cookie_comes_before_the_user(app: Application) {
    app.get("/page")
        .cookie("locale", "sk")
        .acting_as(&member("cs"))
        .header("accept-language", "de")
        .await
        .assert_see("sk");
}

#[laravel::test(app = create)]
async fn the_user_preference_comes_before_accept_language(app: Application) {
    app.get("/page")
        .acting_as(&member("cs"))
        .header("accept-language", "de")
        .await
        .assert_see("cs")
        .assert_header_missing("vary");
}

#[laravel::test(app = create)]
async fn accept_language_is_negotiated_by_quality(app: Application) {
    app.get("/page")
        .header("accept-language", "fr;q=0.9, de-AT;q=0.8, sk;q=0.7")
        .await
        .assert_see("de")
        .assert_header("content-language", "de")
        .assert_header_contains("vary", "Accept-Language");
}

#[laravel::test(app = create)]
async fn the_default_locale_is_used_when_nothing_matches(app: Application) {
    app.get("/page")
        .header("accept-language", "fr")
        .await
        .assert_see("en")
        .assert_header("content-language", "en")
        .assert_header_contains("vary", "Accept-Language");
}

#[laravel::test(app = create)]
async fn unsupported_values_are_skipped(app: Application) {
    app.get("/page")
        .with_session(json!({ "locale": "fr" }))
        .cookie("locale", "sk")
        .await
        .assert_see("sk");
}

#[laravel::test(app = prefixed)]
async fn the_path_prefix_resolver_reads_the_first_segment(app: Application) {
    app.get("/sk/about")
        .header("accept-language", "de")
        .await
        .assert_see("sk");
    app.get("/company/about")
        .header("accept-language", "de")
        .await
        .assert_see("de");
}

#[laravel::test(app = create)]
async fn the_switch_route_stores_the_choice_and_redirects_back(app: Application) {
    app.post("/locale")
        .from("/page")
        .form([("locale", "cs")])
        .await
        .assert_redirect_back()
        .assert_session_has("locale", "cs");

    app.post("/locale")
        .from("/page")
        .form([("locale", "cs")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see("cs");
}

#[laravel::test(app = create)]
async fn the_switch_route_rejects_an_unsupported_locale(app: Application) {
    app.post("/locale")
        .from("/page")
        .form([("locale", "fr")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);
}
