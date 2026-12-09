use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct I18nConfig {
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,
    #[env("APP_LOCALES", separator = ",")]
    pub locales: Vec<String>,
    #[env("I18N_STRICT", default = false)]
    pub strict: bool,
}
