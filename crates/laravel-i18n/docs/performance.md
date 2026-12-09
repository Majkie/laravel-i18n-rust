# Performance

These numbers were measured on an Apple M5 with the package's own benchmarks and the playground application. Run them yourself with the commands shown.

| Area | Target | Measured |
| --- | --- | --- |
| Editing a string in dev | No cargo rebuild; visible on the next request and via HMR | No rebuild. The backend reloads on the next request; the browser updates in place without a reload |
| `t!` compile overhead | No measurable change in app build time at 5,000 keys | 5,000 keys, 50 call sites: within noise (0.37 s against 0.37 s). 5,000 keys, 5,000 call sites: +70 ms (0.47 s against 0.40 s) |
| Backend lookup, no placeholders | No allocation; well under a microsecond | 43 ns with `Translator::get_in`, 64 ns with `trans`, 0 allocations |
| Browser runtime (`core` plus adapter) | About 1.5 kB gzipped | 1.8 kB gzipped (see below) |
| Network | Language chunks requested in parallel with the page chunk; hashed file names with immutable caching | In parallel, both preloaded on first load; hashed file names (see below) |
| Payload | Only keys referenced by JavaScript, only for the active locale | As specified: backend-only keys are absent from every built file |
| Vite build | No separate scan pass; overhead under 100 ms at 5,000 keys | No scan pass; +65 ms at 5,000 keys in 2 locales (+53 ms with a handful of keys) |

## Backend lookups

```shell
cargo bench -p laravel-i18n --bench lookup
```

```
Translator::get_in, plain text               43.0 ns/lookup   0.00 allocations/lookup
Translator::get_in, fallback locale          47.4 ns/lookup   0.00 allocations/lookup
trans, plain text                            64.4 ns/lookup   0.00 allocations/lookup
trans_with, one placeholder                  94.4 ns/lookup   2.00 allocations/lookup
trans_with, plural                          130.0 ns/lookup   3.00 allocations/lookup
```

Messages are parsed into segments when the catalog loads, so a lookup never re-parses a template. A message with placeholders allocates its output string.

## Browser runtime size

`core` with the React adapter is 4.3 kB minified and 1.8 kB gzipped. 0.66 kB of that is the plural rule table: laravel-i18n follows Laravel's `MessageSelector` for about a hundred languages, so that the browser picks exactly the same form as the backend. The browser's `Intl.PluralRules` would be smaller, but its categories don't follow Laravel's form order. Without the table, the formatter, catalog and adapter come to about 1.2 kB.

## Network

When Inertia resolves a page, its language chunks are fetched alongside the page's component. On the first load, `i18n_preload` emits `modulepreload` links, so the chunk starts downloading at the same moment as the page script. Switching locale downloads only the new locale's chunks for the current page.

Language chunks have hashed file names like every other Vite asset, so they can be cached forever. Whether they are depends on how your deployment serves `public/build`: out of the box, the framework's server sends them without a `Cache-Control` header, the same as the rest of your Vite build.
