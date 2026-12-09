# laravel-i18n

Localization for [Laravel for Rust](https://laravel.com/rust) applications, on the backend and in Inertia pages, from one `lang/` directory.

```rust
use laravel_i18n::t;

t!("checkout.items", count = cart.len())
```

```tsx
const t = useT();

t('checkout.items', { count });
```

- Laravel's message syntax: `:name` placeholders and `|` plural forms, with the same plural rules as Laravel.
- `t!` checks keys and parameters at compile time; the frontend gets generated types.
- Write the call first: `lang:sync` adds the keys your code uses to the translation files.
- Lookups without placeholders don't allocate.
- The browser downloads only the strings its JavaScript uses, only for the active locale, in parallel with each page.
- Locale detection from the URL, session, cookie, user preference or `Accept-Language`.
- `lang:check`, `lang:sync` and `lang:types` commands.
- An agent skill that teaches coding agents to localize with the package, installed with `lang:skills`.

Read the [documentation](https://github.com/Majkie/laravel-i18n-rust/blob/main/crates/laravel-i18n/docs/README.md) to get started.

## License

laravel-i18n is open-sourced software licensed under the [MIT license](LICENSE.md).
