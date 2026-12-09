import type { Lang } from './lang.ts';

export const ENTRY = 'virtual:i18n';
export const RESOLVED_ENTRY = '\0' + ENTRY;
export const PAGES_PLACEHOLDER = '@@i18n-pages@@';
export const PLACEHOLDER_PATTERN = /(["'`])@@i18n(?::([^/@]+)\/([^@]+)|-pages)@@\1/g;

export function groupId(locale: string, group: string): string {
    return `${ENTRY}/${locale}/${group}`;
}

export function groupPlaceholder(locale: string, group: string): string {
    return `@@i18n:${locale}/${group}@@`;
}

export function parseGroupId(id: string): { locale: string; group: string } | null {
    const match = /^\0?virtual:i18n\/([^/]+)\/([^/]+)$/.exec(id);
    return match ? { locale: match[1], group: match[2] } : null;
}

export function entryModule(lang: Lang, mode: 'dev' | 'build' | 'ssr'): string {
    const groups = lang.groupNames();
    const lines = ["import { i18n } from '@laravel-i18n/core';"];

    if (mode === 'ssr') {
        const imports = lang.locales.flatMap((locale) => groups.map((group) => ({ locale, group })));
        imports.forEach(({ locale, group }, index) => lines.push(`import g${index} from '${groupId(locale, group)}';`));
        lines.push(
            `i18n.configure({ fallback: ${JSON.stringify(lang.fallback)}, loaders: {}, pages: null, shared: [] });`,
        );
        imports.forEach(({ locale, group }, index) =>
            lines.push(`i18n.set(${JSON.stringify(locale)}, ${JSON.stringify(group)}, g${index});`),
        );
    } else {
        const loaders = lang.locales.map((locale) => {
            const entries = groups.map(
                (group) => `${JSON.stringify(group)}: () => import('${groupId(locale, group)}')`,
            );
            return `${JSON.stringify(locale)}: { ${entries.join(', ')} }`;
        });
        const pages = mode === 'build' ? `...JSON.parse('${PAGES_PLACEHOLDER}')` : 'pages: null, shared: []';
        lines.push(
            `i18n.configure({ fallback: ${JSON.stringify(lang.fallback)}, loaders: { ${loaders.join(', ')} }, ${pages} });`,
        );
    }

    lines.push('export default i18n;');

    return lines.join('\n');
}

export function groupModule(locale: string, group: string, messages: string, hot: boolean): string {
    const lines = [`export default JSON.parse(${JSON.stringify(messages)});`];
    if (hot) {
        lines.unshift("import { i18n } from '@laravel-i18n/core';");
        lines.push(
            `if (import.meta.hot) import.meta.hot.accept((module) => module && i18n.set(${JSON.stringify(locale)}, ${JSON.stringify(group)}, module.default));`,
        );
    }

    return lines.join('\n');
}
