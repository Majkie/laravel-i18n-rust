import { useLocales, useT } from '@laravel-i18n/react';

export function LocaleSwitcher() {
    const t = useT();
    const { locale, available, switchTo } = useLocales();

    return (
        <label className="flex items-center gap-2 text-[#706f6c] dark:text-[#A1A09A]">
            <span className="sr-only">{t('welcome.language')}</span>
            <select
                value={locale}
                onChange={(event) => switchTo(event.target.value)}
                className="rounded-sm border border-[#e3e3e0] bg-transparent px-2 py-1 text-[13px] text-[#1b1b18] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#1b1b18] dark:border-[#3E3E3A] dark:text-[#EDEDEC] dark:focus-visible:outline-[#EDEDEC]"
            >
                {available.map((code) => (
                    <option key={code} value={code}>
                        {new Intl.DisplayNames([code], { type: 'language' }).of(code)}
                    </option>
                ))}
            </select>
        </label>
    );
}
