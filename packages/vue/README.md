# @laravel-i18n/vue

Vue bindings for laravel-i18n.

```vue
<script setup lang="ts">
import { useT } from '@laravel-i18n/vue';

const t = useT();
</script>

<template>
    <p>{{ t('checkout.items', { count }) }}</p>
</template>
```

Read the [documentation](https://github.com/Majkie/laravel-i18n-rust/blob/main/crates/laravel-i18n/docs/README.md).
