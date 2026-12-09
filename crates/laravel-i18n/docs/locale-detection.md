# Locale detection

- [How a request's locale is chosen](#how-a-requests-locale-is-chosen)
- [Using the user's preference](#using-the-users-preference)
- [Choosing the resolvers](#choosing-the-resolvers)
- [The locale switch route](#the-locale-switch-route)

<a name="how-a-requests-locale-is-chosen"></a>
## How a request's locale is chosen

The provider adds `SetLocale` to the `web` middleware group. It tries these sources in order and uses the first supported locale it finds:

1. The `{locale}` route parameter.
2. The `locale` session value, which the locale switch route sets.
3. The `locale` cookie.
4. The `Accept-Language` header, by quality.
5. `APP_LOCALE`.

A value matches a supported locale exactly, ignoring case and `-` versus `_`, or by its language: `de-AT` matches `de`. Unsupported values are skipped.

The middleware sets the `Content-Language` response header, and adds `Accept-Language` to `Vary` when it consulted that header.

<a name="using-the-users-preference"></a>
## Using the user's preference

To use a signed-in user's saved language, implement `HasLocalePreference` on your user model and register the middleware with it. It's checked right before `Accept-Language`:

```rust
use laravel_i18n::{HasLocalePreference, SetLocale};

impl HasLocalePreference for User {
    fn preferred_locale(&self) -> Option<String> {
        self.locale.clone()
    }
}
```

```rust
.with_middleware(|middleware, _| {
    middleware.replace(SetLocale::new().user::<User>());
})
```

<a name="choosing-the-resolvers"></a>
## Choosing the resolvers

Pass your own list to `SetLocale::using` to reorder, remove or add sources. For URLs like `/cs/about`, use the path prefix:

```rust
use laravel_i18n::{Resolver, SetLocale};

middleware.replace(SetLocale::using([
    Resolver::path_prefix(),
    Resolver::session("locale"),
    Resolver::accept_language(),
]));
```

| Resolver | Reads |
| --- | --- |
| `Resolver::route_parameter(name)` | A route parameter |
| `Resolver::path_prefix()` | The first path segment, when it's exactly a supported locale |
| `Resolver::session(key)` | A session value |
| `Resolver::cookie(name)` | A cookie |
| `Resolver::user::<U>()` | The authenticated user's `HasLocalePreference` |
| `Resolver::accept_language()` | The `Accept-Language` header |

<a name="the-locale-switch-route"></a>
## The locale switch route

`POST /locale` with a `locale` field stores the choice in the session and redirects back. An unsupported locale fails validation like any other form. The frontend's `switchTo` posts to it.

To replace it, register the provider with `without_switch_route()` and add your own route. You can reuse the package's handler on another path:

```rust
route.post("/language", laravel_i18n::switcher::store);
```
