mod common;

use laravel::routing::Params;
use laravel::testing::prelude::*;
use laravel_i18n::{set_locale, trans, trans_with};

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/translate/{key}", async |Params(key): Params<String>| {
                    trans(&key).into_string()
                });
                route.get("/apples/{count}", async |Params(count): Params<u32>| {
                    trans_with("messages.apples", &[("count", &count)]).into_string()
                });
                route.get("/switched", async || {
                    set_locale("cs");
                    trans("messages.welcome").into_string()
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn a_route_renders_a_translation_in_each_locale(app: Application) {
    app.get("/translate/messages.welcome")
        .header("accept-language", "en")
        .await
        .assert_ok()
        .assert_see("Welcome");

    app.get("/translate/messages.welcome")
        .header("accept-language", "cs")
        .await
        .assert_ok()
        .assert_see("Vítejte");
}

#[laravel::test(app = create)]
async fn plural_forms_follow_the_locale(app: Application) {
    app.get("/apples/5")
        .header("accept-language", "en")
        .await
        .assert_see("5 apples");
    app.get("/apples/5")
        .header("accept-language", "cs")
        .await
        .assert_see("5 jablek");
    app.get("/apples/3")
        .header("accept-language", "cs")
        .await
        .assert_see("3 jablka");
}

#[laravel::test(app = create)]
async fn nested_keys_are_joined_with_dots(app: Application) {
    app.get("/translate/messages.nested.title")
        .header("accept-language", "cs")
        .await
        .assert_see("Vnořený nadpis");
}

#[laravel::test(app = create)]
async fn a_key_missing_in_the_locale_falls_back_to_the_fallback_locale(app: Application) {
    app.get("/translate/messages.only_english")
        .header("accept-language", "cs")
        .await
        .assert_see("Only in English");
}

#[laravel::test(app = create)]
async fn a_key_missing_everywhere_renders_as_the_key(app: Application) {
    app.get("/translate/messages.missing")
        .await
        .assert_ok()
        .assert_see("messages.missing");
}

#[laravel::test]
async fn strict_mode_turns_a_missing_key_into_an_error() {
    let app = common::configure()
        .with_env("I18N_STRICT", "true")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/missing", async || trans("messages.missing").into_string());
            });
        })
        .create();

    app.get("/missing").await.assert_status(500);
}

#[laravel::test(app = create)]
async fn a_handler_may_change_the_locale(app: Application) {
    app.get("/switched")
        .header("accept-language", "en")
        .await
        .assert_see("Vítejte")
        .assert_header("content-language", "cs");
}

#[laravel::test(app = create)]
async fn the_translator_is_a_container_service(app: Application) {
    let translator = app.resolve::<laravel_i18n::Translator>().await;

    assert_eq!(
        translator.get_in("cs", "messages.greeting", &[("name", &"Ada")]),
        "Ahoj, Ada"
    );
    assert_eq!(translator.locales(), ["cs", "de", "en", "sk"]);
    assert_eq!(translator.fallback_locale(), "en");
}
