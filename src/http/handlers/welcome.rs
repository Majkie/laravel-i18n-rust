use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel_i18n::t;

pub async fn show() -> Page {
    head::merge(
        Head::new()
            .title(t!("welcome.meta.title"))
            .description(t!("welcome.meta.description")),
    );

    inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
}
