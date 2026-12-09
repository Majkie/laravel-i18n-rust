---
name: localizing-laravel-rust-apps
description: Localizes Laravel for Rust applications with laravel-i18n, on the backend (t!, templates, mail, jobs, validation) and in Inertia pages (useT in React, Vue or Svelte), from one lang/ directory. Use when adding or changing any user-facing text, adding a locale, editing files under lang/, translating validation messages or emails, or building a language switcher.
---

# Localizing Laravel for Rust Applications

## 1. Consult the Installed Docs

The `laravel-i18n` crate bundles the Markdown documentation for the exact version this application depends on. Check it before using an API. Laravel PHP's `__()`, `trans_choice` and `Lang` facade, and libraries like i18next or vue-i18n, look similar but behave differently.

Locate the docs directory:

```sh
node .agents/skills/localizing-laravel-rust-apps/scripts/docs-path.mjs
```

| Topic | Guide |
| --- | --- |
| Wiring the provider, Inertia shared prop, Vite plugin, root view | `installation.md` |
| Files, groups, keys, placeholders, plurals, adding a locale | `defining-strings.md` |
| `t!`, `trans`, the current locale, templates, jobs, validation | `backend.md` |
| `useT`, `useLocales`, generated types, lazy loading, SSR | `frontend.md` |
| `SetLocale`, resolvers, user preference, the switch route | `locale-detection.md` |
| Package namespaces and `lang/vendor` overrides | `packages.md` |
| `lang:check`, `lang:sync`, `lang:types` | `tooling.md` |
| What isn't supported, and the workarounds | `known-limitations.md` |

For the framework itself (handlers, validation, queues, tests), use the `writing-laravel-rust-apps` skill and its docs.

## 2. Where Things Live

| Thing | Location |
| --- | --- |
| Translations | `lang/{locale}/{group}.json`, one file per domain or page |
| Overrides of a package's strings | `lang/vendor/{namespace}/{locale}/{group}.json` |
| Provider registration | `src/app.rs`, `I18nServiceProvider::new(laravel_i18n::embed!("lang"))` |
| The locale shared with pages | `HandleInertiaRequests::share`, the `i18n` prop |
| Generated key types | `resources/js/types/i18n.d.ts`, written by the Vite plugin. Commit it; never edit it by hand |
| Language switcher | A component using `useLocales().switchTo` |

`APP_FALLBACK_LOCALE` (default `en`) is the reference locale. Its files define which keys exist and which parameters each takes, for `t!`, the generated types, and `lang:check`. Add every new key to the fallback locale first.

## 3. Writing Strings

- **One string, one key.** Name keys by meaning in `snake_case`, nested by section: `checkout.summary.title`, `checkout.actions.pay`. Name groups after domains or pages (`auth`, `checkout`, `nav`). The group is the unit the browser downloads, so don't put everything in one `app.json`.
- **Never concatenate translated fragments.** Word order differs between languages. Write the whole sentence as one message with placeholders: `"items": ":count items in :cart"`, not `t('items') + ' ' + t('in') + ' ' + cart`. When a link sits inside a sentence, make the link text a complete phrase (`"Read the documentation"`) rather than splitting the sentence around it.
- **Never build keys at runtime.** `` t(`status.${status}`) `` can't be checked at compile time or tree-shaken. Map each case to a literal: `{ pending: t('status.pending'), paid: t('status.paid') }`. On the backend, use a `match` that returns `t!(..)` for each variant.
- **Placeholders** are `:name`; `:Name` capitalizes the value and `:NAME` upper-cases it. All three refer to the parameter `name`. A colon followed by a letter is always a placeholder, so write times and ratios with a digit after the colon (`10:30`) and avoid `Note:text` with no space.
- **Plurals** separate forms with `|` and are picked by `count`: `":count item|:count items"`. Give each locale the number of forms its language needs: English 2, Czech and Polish 3, Arabic 6. Use `{0} Empty|{1} One item|[2,*] :count items` for exact values or ranges.
- Keep punctuation, capitalization and spacing inside the message. Don't add `':'` or `'.'` around a translated string in code.
- Never put user-facing literals in Rust handlers, templates or components. Exceptions: brand names, and data that comes from the database.

## 4. Backend

```rust
use laravel_i18n::t;

t!("auth.failed")
t!("checkout.items", count = cart.len())
t!("mail.welcome.subject", name = &user.name)
```

- `t!` checks a literal key and its parameters against the fallback locale at compile time. Treat its errors as real: fix the key or the JSON, never switch to `trans` to silence one.
- A key that isn't defined yet is a warning in debug builds and an error in release builds. Write the call first, run `laravel lang:sync` to add the key to the fallback locale, then replace its `[untranslated]` value with the real text and translate it in every other locale. Never leave the warning or an `[untranslated]` value behind.
- `trans(key)` and `trans_with(key, &[("name", &value)])` take a runtime key and are unchecked. Use them only when the key really is dynamic, and add the prefix to `lang:check --ignore`.
- `t!` returns a `Translation`: it derefs to `&str` and converts into `String`, so pass it straight to `Head::title`, `invalid!`, `Redirect::with` or mail subjects.
- In MiniJinja templates, use `{{ t("checkout.summary.title") }}` and `{{ t("checkout.items", count=items|length) }}`, and `<html lang="{{ locale() }}">`.
- **Flash messages, page titles, emails and notifications are translated on the backend** with `t!`, because only the server renders them. They arrive in the page already translated; don't translate them again in the component.

### The current locale

`SetLocale` sets the locale for every web request. Read it with `locale()`, change it for the rest of the request with `set_locale("cs")`, and render one piece of work in another locale with `with_locale(locale, async { .. }).await`.

A job dispatched during a request inherits the request's locale. `with_locale` doesn't travel with a job: on a queue worker, a job dispatched inside `with_locale` runs in the request's locale. When a job writes to someone other than the current user, store the recipient's locale on the job and wrap the work in `with_locale(&self.locale, ..)` inside `handle`. Tests use the `sync` queue, which hides this mistake, so follow the pattern even when tests pass.

### Validation messages

Built-in rule messages are English, and `#[validate(rule.message(..))]` only accepts a string literal. To translate a field's messages, follow this pattern exactly:

1. Declare the field as an `Option` with **no** `#[validate(..)]` rules on the struct. Struct rules run first and would report the English message.
2. Add its rules in `ValidatesRequest::rules`, which runs for each request in the request's locale:

```rust
impl ValidatesRequest for StoreOrder {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _request: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("email", [Rule::required().message(t!("validation.email.required"))]))
    }
}
```

Errors added in the handler with `invalid!` can use `t!` directly.

## 5. Frontend

```tsx
import { useT } from '@laravel-i18n/react';

const t = useT();

<p>{t('checkout.items', { count })}</p>
```

- Import from the adapter that matches the app: `@laravel-i18n/react`, `@laravel-i18n/vue` or `@laravel-i18n/svelte`. All three provide `useT`, `useLocale` and `useLocales`. Check `frontend.md` for the Vue (computed refs) and Svelte (runes) shapes.
- Call `useT()` inside the component and pass literal keys. A wrong key or a missing parameter fails `npm run types:check`, which is intended: fix the key.
- The generated types are rewritten when the Vite dev server or build runs. If a newly added key isn't known to `tsc` yet, run `laravel lang:types` (or `cargo run -- lang:types`).
- Don't pass translated strings from Rust as page props when the component can call `t` itself: the Vite plugin only sends the browser the keys its JavaScript references. Pass data (counts, names, statuses) as props and translate in the component.
- Format numbers, dates, currencies and language names with the browser's `Intl` APIs, using the locale from `useLocale()`.
- For a language switcher, use `useLocales()`: `locale`, `available` and `switchTo(code)`. It posts to `/locale` and the page re-renders in place.
- Package strings (`namespace::group.key`) are backend only. The frontend can't `useT` them.

## 6. Adding a Locale

```sh
mkdir lang/de
laravel lang:sync    # copies missing keys, marked "[untranslated] "
```

Translate every `[untranslated]` value, with the right number of plural forms for the language. Add the locale to `APP_LOCALES` if the app sets it. Run `laravel lang:check`.

## 7. Testing

- Request a page in a locale with `.header("accept-language", "cs")`, then assert on the translated text, or with `.assert_inertia().equals("i18n.locale", "cs")`.
- Assert user-visible text through the translation, never by hard-coding the key.
- Don't test the package: plural rules, fallback and locale negotiation are covered by laravel-i18n's own tests. Test that your pages, emails and validation show your messages.

## 8. Before You Finish

Run all of these, and fix what they report:

```sh
laravel lang:check       # missing, undefined, unused, orphaned keys; placeholder and plural mismatches
cargo test
npm run types:check
```

`lang:check` is the only check that catches a key deleted from JSON while Rust code still uses it, because editing `lang/` doesn't recompile the app. If it reports a key as unused that is used through a dynamic prefix, pass `--ignore <prefix>` rather than deleting the key.
