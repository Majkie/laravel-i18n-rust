# @laravel-i18n/svelte

Svelte 5 bindings for laravel-i18n.

```svelte
<script lang="ts">
    import { useT } from '@laravel-i18n/svelte';

    const t = useT();
</script>

<p>{t('checkout.items', { count })}</p>
```

Read the [documentation](https://github.com/Majkie/laravel-i18n-rust/blob/main/crates/laravel-i18n/docs/README.md).
