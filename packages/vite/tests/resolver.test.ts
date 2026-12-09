import { parseAst } from 'vite';
import { describe, expect, it } from 'vitest';
import { wrapResolver } from '../src/resolver.ts';

const wrap = (code: string) => wrapResolver(code, parseAst(code))?.toString() ?? null;

describe('wrapResolver', () => {
    it('wraps the resolve option of createInertiaApp', () => {
        const output = wrap('createInertiaApp({ title: (t) => t, resolve: async (name) => pages[name] });');

        expect(output).toContain("import __i18n from 'virtual:i18n';");
        expect(output).toContain('resolve: __i18n.resolver(async (name) => pages[name])');
    });

    it('wraps a shorthand resolve property', () => {
        expect(wrap('createInertiaApp({ resolve });')).toContain('resolve: __i18n.resolver(resolve)');
    });

    it('leaves code without a resolve option alone', () => {
        expect(wrap('createInertiaApp({ progress: false });')).toBeNull();
        expect(wrap('render({ resolve: () => null });')).toBeNull();
    });
});
