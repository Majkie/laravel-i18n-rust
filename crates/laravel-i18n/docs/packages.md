# Packages

- [Shipping translations](#shipping-translations)
- [Overriding a package's strings](#overriding-a-packages-strings)

<a name="shipping-translations"></a>
## Shipping translations

A package keeps its strings in its own `lang/` directory, with the same layout as an application, and registers them under a namespace from its provider's `config` method:

```rust
impl ServiceProvider for AdminServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        laravel_i18n::namespace(config, "admin", laravel_i18n::embed!("lang"));
    }
}
```

Package keys are written `namespace::group.key`:

```rust
laravel_i18n::trans("admin::resources.create")
```

`t!` doesn't check namespaced keys at compile time, since it only reads the application's own fallback locale. `lang:check` doesn't cover them either.

A package's locales don't add to the application's supported locales: a package can ship a translation the application doesn't offer without enabling that language.

<a name="overriding-a-packages-strings"></a>
## Overriding a package's strings

To change a package's wording, or to translate it into a language the package doesn't ship, put the strings in `lang/vendor/{namespace}/{locale}/{group}.json` in your application:

```
lang/vendor/admin/cs/resources.json
```

The application's strings win key by key. Keys you don't override still come from the package.
