import { type Args, i18n, type Key, localeSwitch, type SharedLocale } from '@laravel-i18n/core';
import { router, usePage } from '@inertiajs/react';
import { useCallback, useSyncExternalStore } from 'react';

export function useLocale(): string {
    return i18n.locale(usePage());
}

export function useT(): <K extends Key>(key: K, ...args: Args<K>) => string {
    const locale = useLocale();
    const version = useSyncExternalStore(i18n.subscribe, i18n.version, i18n.version);

    return useCallback(
        <K extends Key>(key: K, ...[params]: Args<K>) => i18n.translate(locale, key, params),
        [locale, version],
    );
}

export function useLocales(): SharedLocale & { switchTo: (locale: string) => void } {
    const page = usePage();
    const shared = page.props.i18n as SharedLocale | undefined;
    const locale = i18n.locale(page);

    return {
        locale,
        fallback: shared?.fallback ?? locale,
        available: shared?.available ?? [locale],
        switchTo: (next) => router.post(...localeSwitch(next)),
    };
}
