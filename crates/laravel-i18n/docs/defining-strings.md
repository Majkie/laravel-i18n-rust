# Defining strings

- [Files and groups](#files-and-groups)
- [Keys](#keys)
- [Placeholders](#placeholders)
- [Plurals](#plurals)
- [Adding a locale](#adding-a-locale)

<a name="files-and-groups"></a>
## Files and groups

Strings live in `lang/{locale}/{group}.json`, one directory per locale and one file per group:

```
lang/
  en/auth.json
  en/checkout.json
  cs/auth.json
  cs/checkout.json
```

A group is also the unit the browser downloads, so name groups after domains or pages (`auth`, `checkout`, `nav`) rather than letting one file grow to hold everything. A page that only shows checkout strings then downloads only the `checkout` group.

<a name="keys"></a>
## Keys

A key is the group followed by the path to the string, joined with dots. Objects may nest:

```json
{
    "summary": {
        "title": "Order summary"
    }
}
```

The key for the string above, in `lang/en/checkout.json`, is `checkout.summary.title`. Every value must be a string or an object of strings.

Keep each key a complete sentence or label. Don't build a sentence by joining translated fragments, and don't build keys at runtime: word order differs between languages, and a key that only exists at runtime can't be checked or tree-shaken.

<a name="placeholders"></a>
## Placeholders

Messages follow Laravel's syntax. A placeholder is a colon followed by a name:

```json
{
    "greeting": "Hello, :name",
    "signed_in": ":Name signed in",
    "shout": "WELCOME, :NAME"
}
```

`:Name` capitalizes the first letter of the value and `:NAME` upper-cases all of it. All three spellings refer to the parameter `name`. A placeholder whose parameter isn't passed is left in the output as written. A colon that isn't followed by a letter or underscore, such as in `10:30`, is plain text.

<a name="plurals"></a>
## Plurals

Separate plural forms with `|`. The locale's plural rule picks a form from the `count` parameter:

```json
{
    "items": ":count item|:count items"
}
```

```json
{
    "items": ":count položka|:count položky|:count položek"
}
```

English has two forms, Czech three, and Arabic six. The rules and their order follow Laravel's `MessageSelector` exactly.

To pick a form by value instead, start forms with an exact number in braces or a range in brackets, where `*` means unbounded:

```json
{
    "cart": "{0} Your cart is empty|{1} One item|[2,*] :count items"
}
```

The first form whose range matches is used. If none matches, the plural rule decides.

<a name="adding-a-locale"></a>
## Adding a locale

Create the locale's directory, run `lang:sync` to copy every key from the fallback locale marked as untranslated, translate them, and run `lang:check`:

```shell
mkdir lang/de
laravel lang:sync
laravel lang:check
```

If you set `APP_LOCALES`, add the new locale there too. Otherwise it's supported as soon as its directory exists.
