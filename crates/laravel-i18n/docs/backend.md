# Backend

- [Translating with `t!`](#translating-with-t)
- [Dynamic keys](#dynamic-keys)
- [The current locale](#the-current-locale)
- [The `Translator` service](#the-translator-service)
- [Templates](#templates)
- [Mail, notifications and queued jobs](#mail-notifications-and-queued-jobs)
- [Validation messages](#validation-messages)
- [Missing keys](#missing-keys)

<a name="translating-with-t"></a>
## Translating with `t!`

`t!` translates a key into the current locale. Pass parameters by name:

```rust
use laravel_i18n::t;

t!("auth.failed")
t!("checkout.items", count = cart.len())
t!("mail.welcome.subject", name = user.name)
```

When the key is a string literal, `t!` checks it while your application compiles. It reads the fallback locale from `lang/` once per compiler run and reports these mistakes on the key or the argument:

- An argument isn't a placeholder of the message.
- A placeholder has no argument. A message with plural forms needs `count`.
- The key doesn't exist in the fallback locale.

```
error: `checkout.items` is missing `count` (it has plural forms, so it needs `count`)
 --> src/http/handlers/cart.rs:12:8
  |
12 |     t!("checkout.items")
  |        ^^^^^^^^^^^^^^^^
```

A key that doesn't exist yet is the one mistake that depends on the build. A release build fails. A debug build compiles with a warning and shows the key itself, so that you can write the code first and let [`lang:sync`](tooling.md#adding-missing-keys) add the key to the fallback locale:

```
warning: use of deprecated unit struct `UndefinedTranslation`: `cart.empty` isn't defined in `lang/en/cart.json`: run `laravel lang:sync` to add it
```

`lang:check` and `cargo clippy -- -D warnings` both fail on such a key, so it can't pass CI.

Any value that implements `Display` may be a parameter. `t!` returns a `Translation`, which dereferences to `&str` and converts into a `String`, so you can pass it anywhere the framework takes `impl Into<String>`:

```rust
head::merge(Head::new().title(t!("welcome.meta.title")));
```

A message without placeholders is returned without allocating.

The checks run when the application crate compiles, and editing a JSON file doesn't recompile it, so that a string edit never costs a rebuild. The consequence is that deleting a key that code still uses is only caught by `t!` at the next recompile of the application crate. [`lang:check`](tooling.md) covers that gap: run it in CI.

<a name="dynamic-keys"></a>
## Dynamic keys

For a key that's only known at runtime, use `trans` or `trans_with`. They aren't checked at compile time:

```rust
laravel_i18n::trans(&format!("status.{}", order.status))
laravel_i18n::trans_with("checkout.items", &[("count", &cart.len())])
```

`t!` also accepts an expression instead of a literal, and then behaves like `trans_with`.

<a name="the-current-locale"></a>
## The current locale

The locale is stored in the request context under `locale`, so log lines carry it and queued jobs inherit it. `SetLocale` sets it for each request, and you can read or change it anywhere:

```rust
use laravel_i18n::{locale, set_locale, with_locale};

let current = locale();
set_locale("cs");
```

To render something in another locale without changing the request's, such as an email to a user who speaks a different language, wrap it in `with_locale`:

```rust
with_locale(&recipient.locale, async {
    mail::to(&recipient).send(OrderShipped::new(order)?).await
})
.await?;
```

`with_locale` only affects the future you pass it. It doesn't reach a job dispatched inside it: see [Mail, notifications and queued jobs](#mail-notifications-and-queued-jobs).

<a name="the-translator-service"></a>
## The `Translator` service

The catalog is a container singleton. Resolve `Translator` to look up keys in a specific locale or to inspect the supported locales:

```rust
use laravel::container::Inject;
use laravel_i18n::Translator;

pub async fn index(translator: Inject<Translator>) -> String {
    translator.get_in("cs", "checkout.items", &[("count", &3)]).into_string()
}
```

| Method | Returns |
| --- | --- |
| `get(key, parameters)`, `get_in(locale, key, parameters)` | The translation, in the current locale or the given one |
| `has(key)`, `has_in(locale, key)` | Whether the key exists |
| `locales()` | The supported locales |
| `default_locale()`, `fallback_locale()` | `APP_LOCALE` and `APP_FALLBACK_LOCALE` |

In debug builds, the catalog reads `lang/` from disk and reloads it when a file changes, so an edit shows on the next request. Release builds compile the files into the binary.

<a name="templates"></a>
## Templates

MiniJinja templates get two functions. `t` takes the key and named parameters, and `locale` returns the current locale:

```html
<html lang="{{ locale() }}">
    <h1>{{ t("checkout.summary.title") }}</h1>
    <p>{{ t("checkout.items", count=cart|length) }}</p>
```

<a name="mail-notifications-and-queued-jobs"></a>
## Mail, notifications and queued jobs

A job dispatched during a request inherits the request's locale with the rest of its context, so text rendered in the job matches the language of the user who triggered it.

`with_locale` doesn't travel with a job. A job dispatched inside `with_locale` gets the request's locale on a queue worker, not the overriding one. (The `sync` connection, which tests use, runs the job in the same task and hides the difference.) When a job writes to someone else, give the job the recipient's locale and apply it in `handle`:

```rust
#[derive(Queueable, Serialize, Deserialize)]
pub struct SendShippedEmail {
    order_id: i64,
    locale: String,
}

#[job]
impl SendShippedEmail {
    async fn handle(self) -> laravel::Result<()> {
        with_locale(&self.locale, async {
            // Render and send the email...
            Ok(())
        })
        .await
    }
}
```

<a name="validation-messages"></a>
## Validation messages

The framework's built-in validation messages are English, and Laravel for Rust 0.3 has no hook for translating them: `#[validate(rule.message(..))]` only accepts a string literal. Until the framework adds a message resolver, validation messages declared on a struct stay English.

To translate a field's messages, move its rules from the struct into `ValidatesRequest::rules`, which runs for each request and so sees the request's locale:

```rust
use laravel::validation::{Rule, Rules, ValidatesRequest};

#[laravel::input]
pub struct StoreOrder {
    pub email: Option<String>,
}

impl ValidatesRequest for StoreOrder {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("email", [Rule::required().message(t!("validation.email.required"))]))
    }
}
```

Two details make this work, and both matter:

- **Declare no rules for the field on the struct.** Struct rules are checked before the rules you add, so a `#[validate(required)]` on the struct reports its English message and yours is never shown.
- **Make the field an `Option`.** The input is decoded into the struct before `rules` runs. A missing value for a plain `String` field fails decoding with the English message, so `rules` never gets the chance. After validation passes, the value is present, so `unwrap_or_default()` in the handler is safe.

Errors you add yourself with `invalid!` can use `t!` directly.

<a name="missing-keys"></a>
## Missing keys

A key missing in the current locale falls back to the fallback locale, then to the key itself, and a warning is logged once per key. Set `I18N_STRICT=true` in your test environment to turn a missing key into an error instead.
