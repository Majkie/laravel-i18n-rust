mod common;

use laravel::testing::prelude::*;
use laravel::view::{View, view};

fn create() -> Application {
    common::configure()
        .with_views(|views, _| {
            views.namespace("test", "tests/views");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/greeting", async || -> View { view("test::greeting", ()) });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn templates_translate_with_the_request_locale(app: Application) {
    app.get("/greeting")
        .header("accept-language", "cs")
        .await
        .assert_ok()
        .assert_see(r#"<html lang="cs">"#)
        .assert_see("Ahoj, Ada")
        .assert_see("3 jablka");
}
