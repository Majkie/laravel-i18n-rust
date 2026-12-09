# @laravel-i18n/vite

The Vite plugin of laravel-i18n. It turns `lang/` into per-locale language chunks tree-shaken to the keys your pages use, loads them in parallel with each Inertia page, and generates TypeScript declarations for your keys.

```ts
import i18n from '@laravel-i18n/vite';

export default defineConfig({
    plugins: [laravel({ input: 'resources/js/app.tsx' }), inertia(), i18n(), react()],
});
```

Read the [documentation](https://github.com/Majkie/laravel-i18n-rust/blob/main/crates/laravel-i18n/docs/README.md).
