# Changelog

## 0.1.0

The first release, for Laravel for Rust 0.3.

- `lang/{locale}/{group}.json` translation files with Laravel's placeholder and plural syntax.
- `t!`, checked against the fallback locale at compile time, and `trans` for runtime keys.
- Locale detection from the route, session, cookie, user preference and `Accept-Language`, and the `POST /locale` switch route.
- MiniJinja functions and Inertia shared props.
- `@laravel-i18n/vite`, which builds per-group language chunks containing only the keys JavaScript uses, and preloads them per page.
- `@laravel-i18n/react`, `@laravel-i18n/vue` and `@laravel-i18n/svelte` adapters with generated key types.
- `lang:check`, `lang:sync`, `lang:types` and `lang:skills` commands.
- The `localizing-laravel-rust-apps` agent skill.
