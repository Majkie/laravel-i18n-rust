<script lang="ts">
    import { useLocales, useT } from '../src/index.svelte.ts';

    const t = useT();
    const locales = useLocales();
</script>

<button type="button" lang={locales.locale} onclick={() => locales.switchTo('cs')}>
    {t('greeting.hello', { name: 'Ada' })}
</button>
