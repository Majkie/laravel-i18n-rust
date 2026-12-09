import { type Args, i18n, type Key, localeSwitch, type SharedLocale } from '@laravel-i18n/core';
import { router, usePage } from '@inertiajs/vue3';
import { computed, type ComputedRef, onScopeDispose, shallowRef } from 'vue';

export function useLocale(): ComputedRef<string> {
    const page = usePage();
    return computed(() => i18n.locale(page));
}

export function useT(): <K extends Key>(key: K, ...args: Args<K>) => string {
    const page = usePage();
    const version = shallowRef(i18n.version());
    onScopeDispose(i18n.subscribe(() => (version.value = i18n.version())));

    return <K extends Key>(key: K, ...[params]: Args<K>) => {
        void version.value;
        return i18n.translate(i18n.locale(page), key, params);
    };
}

export function useLocales() {
    const page = usePage();
    const shared = computed(() => page.props.i18n as SharedLocale | undefined);
    const locale = computed(() => i18n.locale(page));

    return {
        locale,
        fallback: computed(() => shared.value?.fallback ?? locale.value),
        available: computed(() => shared.value?.available ?? [locale.value]),
        switchTo: (next: string) => router.post(...localeSwitch(next)),
    };
}
