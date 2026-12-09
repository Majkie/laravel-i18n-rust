mod common;

use laravel::routing::Params;
use laravel::testing::prelude::*;
use laravel_i18n::trans;

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/translate/{key}", async |Params(key): Params<String>| {
                    trans(&key).into_string()
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn a_package_namespace_is_translated(app: Application) {
    app.get("/translate/shop::products.title")
        .header("accept-language", "en")
        .await
        .assert_see("Products");
}

#[laravel::test(app = create)]
async fn an_application_override_wins_over_the_package(app: Application) {
    app.get("/translate/shop::products.title")
        .header("accept-language", "cs")
        .await
        .assert_see("Produkty z aplikace");
}

#[laravel::test(app = create)]
async fn keys_the_application_does_not_override_come_from_the_package(app: Application) {
    app.get("/translate/shop::products.empty")
        .header("accept-language", "cs")
        .await
        .assert_see("Zatím žádné produkty");
}

#[laravel::test(app = create)]
async fn package_namespaces_do_not_add_supported_locales(app: Application) {
    let translator = app.resolve::<laravel_i18n::Translator>().await;

    assert_eq!(translator.locales(), ["cs", "de", "en", "sk"]);
}
