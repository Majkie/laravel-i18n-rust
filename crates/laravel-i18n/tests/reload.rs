use std::path::Path;

use laravel::testing::prelude::*;
use laravel_i18n::{I18nServiceProvider, trans};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(I18nServiceProvider::new(laravel_i18n::embed!("tests/reload")));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/status", async || trans("live.status").into_string());
                route.get("/fresh", async || trans("fresh.title").into_string());
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn edited_and_new_files_show_on_the_next_request(app: Application) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reload/en");
    let live = directory.join("live.json");
    let fresh = directory.join("fresh.json");
    std::fs::write(&live, "{\n    \"status\": \"Before\"\n}\n").unwrap();
    let _ = std::fs::remove_file(&fresh);

    app.get("/status").await.assert_see("Before");

    std::fs::write(&live, "{\n    \"status\": \"After edit\"\n}\n").unwrap();
    app.get("/status").await.assert_see("After edit");

    std::fs::write(&fresh, "{\n    \"title\": \"Fresh file\"\n}\n").unwrap();
    app.get("/fresh").await.assert_see("Fresh file");

    std::fs::write(&live, "{\n    \"status\": \"Before\"\n}\n").unwrap();
    std::fs::remove_file(&fresh).unwrap();
}
