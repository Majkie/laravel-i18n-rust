# Installation

- [Requirements](#requirements)
- [Installing the packages](#installing-the-packages)
- [Wiring it up](#wiring-it-up)
- [Configuration](#configuration)

<a name="requirements"></a>
## Requirements

- Laravel for Rust 0.3 or later.
- For the frontend: Inertia 3 with `@inertiajs/vite`, and Vite 7 or later (Vite Plus works).

<a name="installing-the-packages"></a>
## Installing the packages

Add the crate to your application:

```shell
cargo add laravel-i18n
```

The `inertia` and `minijinja` features are on by default. Turn off whichever integration your application doesn't use:

```toml
laravel-i18n = { version = "0.1", default-features = false, features = ["inertia"] }
```

Then add the frontend packages, choosing the adapter for your framework (`react`, `vue` or `svelte`):

```shell
npm install @laravel-i18n/react
npm install --save-dev @laravel-i18n/vite
```

<a name="wiring-it-up"></a>
## Wiring it up

Installation is three lines. First, add the service provider in `src/app.rs`. `embed!` points it at your `lang/` directory:

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_i18n::I18nServiceProvider::new(laravel_i18n::embed!("lang")));
    })
```

The provider adds the [`SetLocale` middleware](locale-detection.md) to the `web` group, registers the `POST /locale` route that switches languages, adds the `t` and `locale` functions to MiniJinja, and registers the `lang:*` commands. If you use coding agents, run `laravel lang:skills` to install the [localization skill](tooling.md#installing-the-agent-skill).

Second, share the locale with your Inertia pages from `HandleInertiaRequests::share`. The frontend reads it from the `i18n` prop, so keep that name:

```rust
Ok(props! {
    i18n => laravel_i18n::inertia::shared(),
    // ...
})
```

Third, add the plugin to `vite.config.ts`, after `inertia()`:

```ts
import inertia from '@inertiajs/vite';
import i18n from '@laravel-i18n/vite';

export default defineConfig({
    plugins: [laravel({ input: 'resources/js/app.tsx' }), inertia(), i18n(), react()],
});
```

That's all. Your `createInertiaApp` call stays as it is: the plugin finds it and loads each page's strings alongside the page.

To render the right `lang` attribute and start downloading the page's strings before any JavaScript runs, update `resources/views/app.html`:

```html
<html lang="{{ locale() }}">
    <head>
        {{ vite("resources/js/app.tsx", "resources/js/pages/" ~ page.component ~ ".tsx") }}
        {{ i18n_preload(page.component) }}
        {{ inertia_head }}
    </head>
```

<a name="configuration"></a>
## Configuration

laravel-i18n reads these settings from the environment:

| Env | Meaning | Default |
| --- | --- | --- |
| `APP_LOCALE` | The default locale | `en` |
| `APP_FALLBACK_LOCALE` | The reference and fallback locale | `en` |
| `APP_LOCALES` | The supported locales, comma separated | The directories found in `lang/` |
| `I18N_STRICT` | Turn a missing key into an error, for tests | `false` |

The fallback locale is the reference: it defines which keys exist and which parameters each one takes. The Vite plugin reads `APP_FALLBACK_LOCALE` and `APP_LOCALES` from the same `.env` file, so both sides agree.

To keep the provider but replace the locale switch route with your own, call `without_switch_route`:

```rust
providers.add(I18nServiceProvider::new(laravel_i18n::embed!("lang")).without_switch_route());
```
