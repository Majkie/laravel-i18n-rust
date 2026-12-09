use std::fmt::Display;

use laravel::view::minijinja::value::{Kwargs, Value};
use laravel::view::minijinja::{Environment, Error};

use crate::catalog;
use crate::locale;

pub(crate) fn register(environment: &mut Environment<'static>) {
    environment.add_function("t", translate);
    environment.add_function("locale", || locale::current().to_string());
    #[cfg(feature = "inertia")]
    environment.add_function("i18n_preload", |component: &str| {
        Value::from_safe_string(crate::inertia::preload_links(component))
    });
}

fn translate(key: &str, parameters: Kwargs) -> Result<String, Error> {
    let values: Vec<(&str, Value)> = parameters
        .args()
        .map(|name| parameters.get::<Value>(name).map(|value| (name, value)))
        .collect::<Result<_, _>>()?;
    let parameters: Vec<(&str, &dyn Display)> = values
        .iter()
        .map(|(name, value)| (*name, value as &dyn Display))
        .collect();

    Ok(catalog::translator().get(key, &parameters).into_string())
}
