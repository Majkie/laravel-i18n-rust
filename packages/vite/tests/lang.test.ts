import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { Lang } from '../src/lang.ts';

const directory = fileURLToPath(new URL('../../../crates/laravel-i18n/fixtures/lang', import.meta.url));

describe('Lang', () => {
    it('finds locales and flattens nested keys', () => {
        const lang = Lang.read(directory, 'en', []);

        expect(lang.locales).toEqual(['cs', 'en']);
        expect(lang.groupNames()).toEqual(['auth', 'shop']);
        expect(lang.keys()).toContain('shop.nested.deep.key');
    });

    it('fills a locale from the fallback at build time', () => {
        const merged = Lang.read(directory, 'en', []).merged('cs', 'shop');

        expect(merged.title).toBe('Obchod');
        expect(merged.greeting).toBe('Hello, :name');
    });

    it('uses the configured locales and always includes the fallback', () => {
        expect(Lang.read(directory, 'en', ['de']).locales).toEqual(['de', 'en']);
    });
});
