import { isPlural, placeholders } from '@laravel-i18n/core/compile';
import type { Lang } from './lang.ts';

export function declarations(lang: Lang): string {
    const entries = [...lang.reference()]
        .flatMap(([group, strings]) => Object.entries(strings).map(([key, source]) => [`${group}.${key}`, source]))
        .sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0))
        .map(([key, source]) => `            '${escape(key)}': ${parameters(source)};`);

    return [
        "declare module '@laravel-i18n/core' {",
        '    interface Register {',
        '        messages: {',
        ...entries,
        '        };',
        '    }',
        '}',
        '',
        'export {};',
        '',
    ].join('\n');
}

function parameters(source: string): string {
    const plural = isPlural(source);
    const names = [...new Set([...placeholders(source), ...(plural ? ['count'] : [])])].sort();
    if (names.length === 0) {
        return 'Record<never, never>';
    }

    const types = names.map((name) => `${name}: ${plural && name === 'count' ? 'number' : 'string | number'}`);

    return `{ ${types.join('; ')} }`;
}

function escape(key: string): string {
    return key.replace(/\\/g, '\\\\').replace(/'/g, "\\'");
}
