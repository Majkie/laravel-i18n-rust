# Known limitations

- **Validation messages are English.** Laravel for Rust 0.3 has no hook for translating built-in validation messages, and `#[validate(rule.message(..))]` only accepts a string literal. To translate a field's messages, move its rules into `ValidatesRequest::rules` and declare the field as an `Option` with no rules on the struct. See [Validation messages](backend.md#validation-messages).
- **`with_locale` doesn't reach queued jobs.** A job dispatched inside `with_locale` runs in the request's locale on a queue worker. Pass the locale to the job and call `with_locale` in its `handle`. See [Mail, notifications and queued jobs](backend.md#mail-notifications-and-queued-jobs).
- **A deleted key is caught at the next recompile.** Editing `lang/` doesn't recompile the application, so `t!` only notices a removed key when the application crate next compiles. Run `lang:check` in CI.
- **Namespaced keys aren't checked.** `t!` and `lang:check` only know the application's own keys, so `namespace::group.key` keys are checked at runtime only.
- **Package strings are backend only.** The Vite plugin reads the application's `lang/` and never runs cargo, so it can't see strings that a package compiles into its crate. `useT` covers the application's own groups.
- **The page title doesn't change on a same-URL locale switch.** Inertia 3.8 only re-applies the server-rendered head (`head::merge`) after a visit that changes the URL. After switching locale, the page's text updates immediately, but a title set on the server keeps the previous language until the next navigation.
- **Not yet supported:** ICU select and gender messages, and number and date formatting on the backend. On the frontend, use the browser's `Intl` APIs.
