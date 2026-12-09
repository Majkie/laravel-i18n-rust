mod common;

use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use laravel_i18n::trans;
use serde_json::json;

#[laravel::input]
pub struct Signup {
    pub email: Option<String>,
}

impl ValidatesRequest for Signup {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("email", [Rule::required().message(trans("messages.email_required"))]))
    }
}

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/signups", async |Valid(_): Valid<Signup>| "ok");
                route.post("/invitations", async || -> laravel::Result<&'static str> {
                    invalid!(email => trans("messages.email_required"));
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn rules_added_per_request_use_the_requests_locale(app: Application) {
    app.post("/signups")
        .header("accept-language", "cs")
        .json(json!({}))
        .await
        .assert_invalid_messages(&[("email", "Zadejte prosím svůj e-mail.")]);

    app.post("/signups")
        .header("accept-language", "en")
        .json(json!({}))
        .await
        .assert_invalid_messages(&[("email", "Please enter your email address.")]);
}

#[laravel::test(app = create)]
async fn errors_added_in_a_handler_use_the_requests_locale(app: Application) {
    app.post("/invitations")
        .header("accept-language", "cs")
        .json(json!({}))
        .await
        .assert_invalid_messages(&[("email", "Zadejte prosím svůj e-mail.")]);
}
