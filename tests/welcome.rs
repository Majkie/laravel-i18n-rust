use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_welcome_page_follows_the_browser_language(app: Application) {
    app.get("/")
        .header("accept-language", "cs")
        .await
        .assert_see("<title data-inertia=\"title\">Vítejte · Laravel</title>")
        .assert_header("content-language", "cs")
        .assert_inertia()
        .component("Welcome")
        .equals("i18n.locale", "cs")
        .equals("i18n.available", ["cs", "en"]);
}

#[laravel::test]
async fn visitors_can_switch_the_language(app: Application) {
    app.post("/locale")
        .from("/")
        .form([("locale", "cs")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .equals("i18n.locale", "cs");
}
