# laravel-i18n documentation

Localization for Laravel for Rust applications. One `lang/` directory of JSON files feeds the backend (`t!`, MiniJinja templates, mail and jobs) and the Inertia frontend (`useT`), with compile-time key checks on both sides.

Read the pages in this order, or jump to the one you need.

1. [Installation](installation.md): the three steps that wire the backend and the frontend.
2. [Defining strings](defining-strings.md): files, groups, keys, placeholders and plurals.
3. [Backend](backend.md): `t!`, `trans`, the current locale, templates, mail and queued jobs, validation.
4. [Frontend](frontend.md): `useT`, the Vite plugin, generated types, lazy loading and SSR.
5. [Locale detection](locale-detection.md): the `SetLocale` middleware, its resolvers and the locale switch route.
6. [Packages](packages.md): shipping translations from a package and overriding them in the application.
7. [Tooling](tooling.md): `lang:check`, `lang:sync`, `lang:types` and the agent skill.
8. [Performance](performance.md): what the package costs, measured.
9. [Known limitations](known-limitations.md)
