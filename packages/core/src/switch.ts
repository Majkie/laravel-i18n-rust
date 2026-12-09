export function localeSwitch(locale: string) {
    return ['/locale', { locale }, { preserveScroll: true, preserveState: true }] as const;
}
