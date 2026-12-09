use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::catalog::{Translations, Translator};
use crate::files::LangFiles;
use crate::middleware::SetLocale;
use crate::switcher;

pub struct I18nServiceProvider {
    files: LangFiles,
    switch_route: bool,
}

impl I18nServiceProvider {
    #[must_use]
    pub const fn new(files: LangFiles) -> Self {
        Self {
            files,
            switch_route: true,
        }
    }

    #[must_use]
    pub const fn without_switch_route(mut self) -> Self {
        self.switch_route = false;
        self
    }
}

impl ServiceProvider for I18nServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        Translations::of(config).set_application(self.files);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));

        app.singleton(async |app| {
            let config = app.config();
            Ok::<Translator, laravel::Error>(config.section::<Translations>().boot(config)?.clone())
        });

        app.middleware().web(|web| {
            web.append(SetLocale::new());
        });

        if self.switch_route {
            app.routing().web(|route| {
                route.post("/locale", switcher::store);
            });
        }

        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::view::register);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let config = app.config();
        config.section::<Translations>().boot(config)?;
        Ok(())
    }
}
