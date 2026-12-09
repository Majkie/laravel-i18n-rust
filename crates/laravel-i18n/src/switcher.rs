use laravel::http::Redirect;
use laravel::session::Session;
use laravel::validation::{Valid, invalid};

use crate::catalog;
use crate::middleware::SESSION_KEY;

#[laravel::input]
#[validate(anyone)]
pub struct LocaleChoice {
    #[validate(required)]
    pub locale: String,
}

pub async fn store(session: Session, Valid(choice): Valid<LocaleChoice>) -> laravel::Result<Redirect> {
    let Some(locale) = catalog::translator().supports(&choice.locale) else {
        invalid!(locale => "The selected locale isn't available.");
    };

    session.put(SESSION_KEY, locale);

    Ok(Redirect::back())
}
