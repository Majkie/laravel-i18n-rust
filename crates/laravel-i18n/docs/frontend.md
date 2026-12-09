# Frontend

- [Translating in components](#translating-in-components)
- [Vue and Svelte](#vue-and-svelte)
- [Switching locale](#switching-locale)
- [Generated types](#generated-types)
- [How strings reach the browser](#how-strings-reach-the-browser)
- [Dynamic keys](#dynamic-keys)
- [Server-side rendering](#server-side-rendering)
- [Plugin options](#plugin-options)

<a name="translating-in-components"></a>
## Translating in components

`useT` returns a function that translates into the page's locale:

```tsx
import { useT } from '@laravel-i18n/react';

export default function Cart({ count }: { count: number }) {
    const t = useT();

    return <p>{t('checkout.items', { count })}</p>;
}
```

Placeholders and plurals work exactly as on the backend. Both sides run the same conformance fixtures. Numbers and dates aren't formatted by laravel-i18n: use the browser's `Intl` APIs.

Strings that the server produces, such as flash messages and validation errors, arrive already translated and need no client catalog.

<a name="vue-and-svelte"></a>
## Vue and Svelte

`@laravel-i18n/vue` and `@laravel-i18n/svelte` offer the same three functions as the React adapter: `useT`, `useLocale` and `useLocales`. In Vue, `useLocale` and the fields of `useLocales` are computed refs:

```vue
<script setup lang="ts">
import { useLocales, useT } from '@laravel-i18n/vue';

const t = useT();
const { locale, available, switchTo } = useLocales();
</script>

<template>
    <p>{{ t('checkout.items', { count }) }}</p>
    <select :value="locale" @change="switchTo(($event.target as HTMLSelectElement).value)">
        <option v-for="code in available" :key="code" :value="code">{{ code }}</option>
    </select>
</template>
```

In Svelte 5, the values are reactive through runes: read `useLocale().current`, and the fields of `useLocales()`, in your markup:

```svelte
<script lang="ts">
    import { useLocales, useT } from '@laravel-i18n/svelte';

    const t = useT();
    const locales = useLocales();
</script>

<p>{t('checkout.items', { count })}</p>
<select value={locales.locale} onchange={(event) => locales.switchTo(event.currentTarget.value)}>
    {#each locales.available as code}
        <option value={code}>{code}</option>
    {/each}
</select>
```

<a name="switching-locale"></a>
## Switching locale

`useLocales` returns the current locale, the supported ones, and `switchTo`, which posts to the locale switch route. Inertia follows the redirect back, the page's strings for the new locale are loaded, and the page re-renders without a full reload:

```tsx
import { useLocales } from '@laravel-i18n/react';

export function LanguagePicker() {
    const { locale, available, switchTo } = useLocales();

    return (
        <select value={locale} onChange={(event) => switchTo(event.target.value)}>
            {available.map((code) => (
                <option key={code} value={code}>
                    {new Intl.DisplayNames([code], { type: 'language' }).of(code)}
                </option>
            ))}
        </select>
    );
}
```

`useLocale` returns only the current locale.

<a name="generated-types"></a>
## Generated types

The plugin writes `resources/js/types/i18n.d.ts` from the fallback locale and rewrites it when a file changes. With it, keys autocomplete, and a wrong key, a missing parameter or an unknown one fails `tsc`:

```
error TS2345: Argument of type '"checkout.itmes"' is not assignable to parameter of type 'Key'.
```

Commit the file so type checks in CI don't need Vite to run first. `laravel lang:types` writes the same file without Vite.

<a name="how-strings-reach-the-browser"></a>
## How strings reach the browser

The plugin reads `lang/` directly and never runs cargo, so frontend builds stay independent of the Rust build.

In production builds:

- Each group becomes one small JavaScript chunk per locale, with a hashed file name.
- A chunk only contains the keys that your JavaScript references with a literal key. Strings that only the backend uses, such as email text, never reach the browser.
- Keys missing in a locale are filled from the fallback locale inside that locale's chunk, so the browser only ever downloads one locale.
- Messages with placeholders or plurals are emitted pre-parsed, so the browser does no parsing.
- The plugin records which groups each Inertia page uses. When Inertia resolves a page, its language chunks are fetched in parallel with the page's component, and on the first load `i18n_preload` adds `modulepreload` links for them.

In development, the plugin serves whole groups and updates them in place when you edit a file, without a page reload.

<a name="dynamic-keys"></a>
## Dynamic keys

A key built at runtime, such as `` t(`status.${status}`) ``, can't be tree-shaken: the plugin can't tell which keys it will produce. The build warns about it. Include the keys explicitly with a prefix:

```ts
i18n({ include: ['status.'] });
```

Prefer a literal per case, which keeps type checks and tree-shaking:

```ts
const labels = { pending: t('status.pending'), paid: t('status.paid') };
```

<a name="server-side-rendering"></a>
## Server-side rendering

The SSR bundle imports every group eagerly, since there's no network in Node. Each render reads its locale from the page props of the request being rendered, so concurrent renders in different locales don't interfere, and the server and client output match.

<a name="plugin-options"></a>
## Plugin options

| Option | Meaning | Default |
| --- | --- | --- |
| `lang` | The translations directory | `'lang'` |
| `pages` | The Inertia pages directory | `'resources/js/pages'` |
| `types` | Where to write the declarations, or `false` | `'resources/js/types/i18n.d.ts'` |
| `include` | Key prefixes to always include | `[]` |
| `manifest` | The build manifest the server reads for preload links | `'i18n.json'` |
