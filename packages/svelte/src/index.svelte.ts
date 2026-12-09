import { type Args, i18n, type Key, localeSwitch, type SharedLocale } from '@laravel-i18n/core';
import { page, router } from '@inertiajs/svelte';

let version = $state(i18n.version());
i18n.subscribe(() => (version = i18n.version()));

export function useLocale(): { readonly current: string } {
    return {
        get current() {
            return i18n.locale(page);
        },
    };
}

export function useT(): <K extends Key>(key: K, ...args: Args<K>) => string {
    return <K extends Key>(key: K, ...[params]: Args<K>) => {
        void version;
        return i18n.translate(i18n.locale(page), key, params);
    };
}

export function useLocales() {
    const shared = () => page.props.i18n as SharedLocale | undefined;

    return {
        get locale() {
            return i18n.locale(page);
        },
        get fallback() {
            return shared()?.fallback ?? i18n.locale(page);
        },
        get available() {
            return shared()?.available ?? [i18n.locale(page)];
        },
        switchTo: (next: string) => router.post(...localeSwitch(next)),
    };
}
