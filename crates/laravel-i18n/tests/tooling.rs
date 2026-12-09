use std::path::Path;

use laravel::testing::prelude::*;
use laravel_i18n::{I18nServiceProvider, LangFiles};

fn app(files: LangFiles) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("APP_LOCALE", "en"), ("APP_FALLBACK_LOCALE", "en")])
        .with_providers(|providers| {
            providers.add(I18nServiceProvider::new(files));
        })
        .create()
}

fn clean() -> Application {
    app(laravel_i18n::embed!("tests/tooling/clean/lang"))
}

fn broken() -> Application {
    app(laravel_i18n::embed!("tests/tooling/broken/lang"))
}

fn sync() -> Application {
    app(laravel_i18n::embed!("tests/tooling/sync/lang"))
}

fn stubs() -> Application {
    app(laravel_i18n::embed!("tests/tooling/stubs/lang"))
}

fn fixtures() -> Application {
    app(laravel_i18n::embed!("fixtures/lang"))
}

#[laravel::test(app = clean)]
async fn check_passes_on_complete_translations(app: Application) {
    app.command("lang:check --path tests/tooling/clean/src")
        .await
        .assert_successful()
        .assert_error_output_contains("The translations of 2 locales are complete.");
}

#[laravel::test(app = broken)]
async fn check_reports_a_missing_key(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("shop.title")
        .assert_output_contains("is missing");
}

#[laravel::test(app = broken)]
async fn check_reports_a_key_used_nowhere(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("shop.unused")
        .assert_output_contains("isn't used in Rust, JavaScript or templates");
}

#[laravel::test(app = broken)]
async fn check_reports_placeholders_that_differ_from_the_fallback(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("has the placeholders :nam but `en` has :name");
}

#[laravel::test(app = broken)]
async fn check_reports_a_key_the_fallback_locale_doesnt_have(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("shop.renamed")
        .assert_output_contains("isn't in the fallback locale `en`");
}

#[laravel::test(app = broken)]
async fn check_reports_the_wrong_number_of_plural_forms(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("has 2 plural forms but `cs` needs 3");
}

#[laravel::test(app = broken)]
async fn check_reports_dynamically_used_keys_unless_ignored(app: Application) {
    app.command("lang:check --path tests/tooling/broken/src")
        .await
        .assert_output_contains("shop.status.pending");

    app.command("lang:check --path tests/tooling/broken/src --ignore shop.status.")
        .await
        .assert_output_missing("shop.status.pending");
}

#[laravel::test(app = sync)]
async fn sync_adds_missing_keys_marked_as_untranslated(app: Application) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/tooling/sync/lang");
    let reference = "{\n    \"title\": \"Shop\",\n    \"status\": {\n        \"pending\": \"Pending\",\n        \"paid\": \"Paid\"\n    }\n}\n";
    let partial = "{\n    \"title\": \"Obchod\",\n    \"status\": {\n        \"pending\": \"Čeká\"\n    }\n}\n";
    std::fs::write(directory.join("en/shop.json"), reference).unwrap();
    std::fs::write(directory.join("cs/shop.json"), partial).unwrap();

    app.command("lang:sync --path tests/tooling/sync/none")
        .await
        .assert_successful()
        .assert_error_output_contains("Added 1 keys to tests/tooling/sync/lang/cs/shop.json")
        .assert_error_output_contains("Added 3 keys to tests/tooling/sync/lang/de/shop.json");
    let synced = std::fs::read_to_string(directory.join("cs/shop.json")).unwrap();
    let created = std::fs::read_to_string(directory.join("de/shop.json")).unwrap();

    app.command("lang:sync --path tests/tooling/sync/none")
        .await
        .assert_successful()
        .assert_error_output_contains("Every locale has every key.");

    std::fs::write(directory.join("cs/shop.json"), partial).unwrap();
    std::fs::remove_file(directory.join("de/shop.json")).unwrap();
    assert!(created.contains("\"pending\": \"[untranslated] Pending\""));
    assert_eq!(
        synced,
        "{\n    \"title\": \"Obchod\",\n    \"status\": {\n        \"pending\": \"Čeká\",\n        \"paid\": \"[untranslated] Paid\"\n    }\n}\n"
    );
}

#[laravel::test(app = stubs)]
async fn sync_defines_the_keys_the_code_uses(app: Application) {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/tooling/stubs/lang");
    let reference = "{\n    \"title\": \"Shop\"\n}\n";
    std::fs::write(directory.join("en/shop.json"), reference).unwrap();
    std::fs::write(directory.join("cs/shop.json"), "{\n    \"title\": \"Obchod\"\n}\n").unwrap();
    let _ = std::fs::remove_file(directory.join("en/cart.json"));
    let _ = std::fs::remove_file(directory.join("cs/cart.json"));

    app.command("lang:check --path tests/tooling/stubs/src")
        .await
        .assert_exit_code(1)
        .assert_output_contains("cart.items")
        .assert_output_contains("is used but isn't defined");

    app.command("lang:sync --path tests/tooling/stubs/src")
        .await
        .assert_successful()
        .assert_error_output_contains("Added 2 keys to tests/tooling/stubs/lang/en/shop.json")
        .assert_error_output_contains("Added 1 keys to tests/tooling/stubs/lang/en/cart.json")
        .assert_error_output_contains("Added 1 keys to tests/tooling/stubs/lang/cs/cart.json")
        .assert_error_output_contains("`shop.title.long` can't be added");
    let shop = std::fs::read_to_string(directory.join("en/shop.json")).unwrap();
    let cart = std::fs::read_to_string(directory.join("en/cart.json")).unwrap();
    let translated = std::fs::read_to_string(directory.join("cs/cart.json")).unwrap();

    std::fs::write(directory.join("en/shop.json"), reference).unwrap();
    std::fs::write(directory.join("cs/shop.json"), "{\n    \"title\": \"Obchod\"\n}\n").unwrap();
    std::fs::remove_file(directory.join("en/cart.json")).unwrap();
    std::fs::remove_file(directory.join("cs/cart.json")).unwrap();
    assert_eq!(
        shop,
        "{\n    \"title\": \"Shop\",\n    \"empty_state\": \"[untranslated] Empty state\",\n    \"status\": {\n        \"paid\": \"[untranslated] Paid\"\n    }\n}\n"
    );
    assert_eq!(cart, "{\n    \"items\": \"[untranslated] Items :count :owner\"\n}\n");
    assert_eq!(translated, cart);
}

#[laravel::test(app = fixtures)]
async fn types_match_the_shared_declarations_fixture(app: Application) {
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join("i18n.d.ts");
    let _ = std::fs::remove_file(&output);

    app.command(&format!("lang:types --output {}", output.display()))
        .await
        .assert_successful();

    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/declarations.d.ts")).unwrap();
    assert_eq!(std::fs::read_to_string(&output).unwrap(), expected);
}

#[laravel::test(app = clean)]
async fn skills_installs_the_agent_skill(app: Application) {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("laravel-i18n-skills");
    let _ = std::fs::remove_dir_all(&directory);
    let command = format!("lang:skills --path {}", directory.display());

    app.command(&command)
        .await
        .assert_successful()
        .assert_error_output_contains("Installed the `localizing-laravel-rust-apps` skill.");
    app.command(&command)
        .await
        .assert_successful()
        .assert_error_output_contains("is up to date");

    let skill = std::fs::read_to_string(directory.join("localizing-laravel-rust-apps/SKILL.md")).unwrap();
    assert!(skill.starts_with("---\nname: localizing-laravel-rust-apps\n"));
    assert!(
        directory
            .join("localizing-laravel-rust-apps/scripts/docs-path.mjs")
            .is_file()
    );
}
