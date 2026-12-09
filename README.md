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

## Installation

```shell
cargo add laravel-i18n
npm install @laravel-i18n/react
npm install --save-dev @laravel-i18n/vite
```

Use `@laravel-i18n/vue` or `@laravel-i18n/svelte` in place of the React adapter. Then follow the [installation guide](crates/laravel-i18n/docs/installation.md).

## Documentation

1. [Installation](crates/laravel-i18n/docs/installation.md)
2. [Defining strings](crates/laravel-i18n/docs/defining-strings.md)
3. [Backend](crates/laravel-i18n/docs/backend.md)
4. [Frontend](crates/laravel-i18n/docs/frontend.md)
5. [Locale detection](crates/laravel-i18n/docs/locale-detection.md)
6. [Packages](crates/laravel-i18n/docs/packages.md)
7. [Tooling](crates/laravel-i18n/docs/tooling.md)
8. [Performance](crates/laravel-i18n/docs/performance.md)
9. [Known limitations](crates/laravel-i18n/docs/known-limitations.md)

## What's in this repository

| Path | Published as | What it is |
| --- | --- | --- |
| `crates/laravel-i18n` | [`laravel-i18n`](https://crates.io/crates/laravel-i18n) | The crate: catalog, locale detection, commands, docs and the agent skill. |
| `crates/laravel-i18n-macros` | [`laravel-i18n-macros`](https://crates.io/crates/laravel-i18n-macros) | The `t!` and `embed!` macros. Use them through `laravel-i18n`. |
| `packages/core` | `@laravel-i18n/core` | The framework-agnostic browser runtime. |
| `packages/vite` | `@laravel-i18n/vite` | The Vite plugin that builds the language chunks. |
| `packages/react`, `packages/vue`, `packages/svelte` | `@laravel-i18n/react`, `vue`, `svelte` | The framework adapters. |

The repository root is a Laravel for Rust application that uses the crate and the packages from the workspace. It is the playground for developing them.

## Development

```shell
npm install          # also builds the packages into packages/*/dist
cp .env.example .env
npm run dev          # the playground: server, queue worker and Vite
```

After changing a package's source, run `npm run build:packages` so that the playground picks it up.

```shell
cargo test --workspace
cargo clippy --all-targets --workspace -- -D warnings
cargo fmt --all --check
npm test
npm run types:check
npm run check
```

The Rust and TypeScript message formatters must agree. Both run the cases in `crates/laravel-i18n/fixtures/messages.json`, so add a case there when you change either.

## License

laravel-i18n is open-sourced software licensed under the [MIT license](LICENSE.md).
