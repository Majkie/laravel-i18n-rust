mod common;

use std::sync::Mutex;

use laravel::queue::{Queueable, job};
use laravel::testing::prelude::*;
use laravel_i18n::{trans_with, with_locale};
use serde::{Deserialize, Serialize};

static RENDERED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Queueable, Serialize, Deserialize)]
pub struct SendGreeting;

#[job]
impl SendGreeting {
    async fn handle(self) -> laravel::Result<()> {
        let greeting = || trans_with("messages.greeting", &[("name", &"Ada")]).into_string();

        let inherited = greeting();
        let overridden = with_locale("en", async { greeting() }).await;
        RENDERED.lock().unwrap().extend([inherited, overridden]);

        Ok(())
    }
}

fn create() -> Application {
    common::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.post("/greetings", async || -> laravel::Result<&'static str> {
                    SendGreeting.dispatch().await?;
                    Ok("queued")
                });
            });
        })
        .create()
}

#[laravel::test(app = create)]
async fn a_queued_job_renders_in_the_dispatching_requests_locale(app: Application) {
    app.post("/greetings").header("accept-language", "cs").await.assert_ok();

    assert_eq!(*RENDERED.lock().unwrap(), ["Ahoj, Ada", "Hello, Ada"]);
}
