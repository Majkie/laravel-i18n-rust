# Tooling

- [Checking translations](#checking-translations)
- [Adding missing keys](#adding-missing-keys)
- [Generating types](#generating-types)
- [Running in CI](#running-in-ci)
- [Installing the agent skill](#installing-the-agent-skill)

<a name="checking-translations"></a>
## Checking translations

`lang:check` reads `lang/` and reports, per locale and key:

- A key of the fallback locale that's missing in another locale.
- A key in another locale that the fallback locale doesn't have, usually left behind when a key was renamed.
- A key that code translates with `t!`, `t` or `trans` but the fallback locale doesn't define.
- A key that no Rust file, JavaScript or TypeScript file, or template references.
- A message whose placeholders differ from the fallback locale's.
- A plural message with the wrong number of forms for its locale, such as two forms in Czech, which needs three.

```shell
laravel lang:check
```

It exits with a non-zero status when it finds a problem, so run it in CI. It's what catches a deleted key that code still uses before the application is recompiled.

Usage is found by searching `src/` and `resources/` for quoted strings that match a key. To search other directories, pass `--path` once per directory. A key that's only used with a dynamic prefix, such as `status.` in `` t(`status.${s}`) ``, is reported as unused. Exclude such prefixes with `--ignore`:

```shell
laravel lang:check --path src --path resources/js --ignore status.
```

<a name="adding-missing-keys"></a>
## Adding missing keys

`lang:sync` adds the keys that are missing, in two steps, and marks every value it writes so they're easy to find.

First it adds the keys your code uses to the fallback locale. Write the call, then run the command:

```rust
t!("cart.items", count = cart.len())
```

```shell
laravel lang:sync
```

```json
{
    "items": "[untranslated] Items :count"
}
```

The key's last segment becomes the text and the call's named parameters become placeholders. A key in a new group creates the group's file. Calls to `t!`, `t`, `trans` and `trans_with` with a literal key are found in `src/` and `resources/`; pass `--path` to search elsewhere. In a debug build, `t!` only [warns about a key that isn't defined yet](backend.md#translating-with-t), so the application still compiles and can run the command.

Then it copies every key that another locale is missing from the fallback locale, into the same place in the file, and creates missing group files:

```json
{
    "paid": "[untranslated] Paid"
}
```

Search for `[untranslated]` to write and translate them. Plural messages copied this way keep the fallback's number of forms, so `lang:check` keeps flagging them until they're translated.

<a name="generating-types"></a>
## Generating types

`lang:types` writes the TypeScript declarations for your keys, the same file the Vite plugin writes, without running Vite:

```shell
laravel lang:types
laravel lang:types --output resources/js/types/i18n.d.ts
```

Both generators are tested against the same fixture, so they produce identical output.

<a name="running-in-ci"></a>
## Running in CI

`lang:check` exits with a non-zero status on any problem, and an undefined `t!` key is a compiler warning in debug builds, so two steps keep translations from drifting. For GitHub Actions:

```yaml
name: Translations

on:
    push:
        branches: [main]
    pull_request:

jobs:
    translations:
        runs-on: ubuntu-latest
        steps:
            - uses: actions/checkout@v7

            - uses: dtolnay/rust-toolchain@stable
              with:
                  components: clippy

            - uses: Swatinem/rust-cache@v2

            - name: Check keys used in Rust
              run: cargo clippy --all-targets -- -D warnings

            - name: Check translations
              run: cargo run -- lang:check

            - uses: actions/setup-node@v7
              with:
                  node-version: 24
                  cache: npm

            - run: npm ci

            - name: Check keys used in TypeScript
              run: npm run types:check
```

The generated `resources/js/types/i18n.d.ts` should be committed, so that the type check doesn't need a build first. If you'd rather not commit it, run `cargo run -- lang:types` before the type check.

<a name="installing-the-agent-skill"></a>
## Installing the agent skill

The crate ships an agent skill, `localizing-laravel-rust-apps`, that teaches coding agents how to localize an application with this package: where strings live, `t!` and `useT`, translated validation and emails, and running `lang:check` before finishing. `lang:skills` copies it into `.agents/skills/` and lists it in `AGENTS.md`:

```shell
laravel lang:skills
laravel lang:skills --path .claude/skills
```

Run it again after upgrading laravel-i18n to update the skill.
