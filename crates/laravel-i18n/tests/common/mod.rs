#![allow(dead_code)]

use laravel::config::{Config, Env};
use laravel::foundation::{ApplicationBuilder, ServiceProvider};
use laravel::testing::prelude::*;
use laravel_i18n::I18nServiceProvider;

pub struct ShopServiceProvider;

impl ServiceProvider for ShopServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        laravel_i18n::namespace(config, "shop", laravel_i18n::embed!("tests/packages/shop/lang"));
    }
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_LOCALE", "en"),
            ("APP_FALLBACK_LOCALE", "en"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .with_providers(|providers| {
            providers.add(ShopServiceProvider);
            providers.add(I18nServiceProvider::new(laravel_i18n::embed!("tests/lang")));
        })
}

pub fn create() -> Application {
    configure().create()
}
