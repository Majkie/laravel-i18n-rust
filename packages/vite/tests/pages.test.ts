import { describe, expect, it } from 'vitest';
import { pageMap } from '../src/pages.ts';

describe('pageMap', () => {
    it('maps each page to the groups its static imports use, and entries to shared groups', () => {
        const imports: Record<string, string[]> = {
            '/app/resources/js/app.tsx': ['/app/resources/js/layout.tsx'],
            '/app/resources/js/layout.tsx': [],
            '/app/resources/js/pages/Checkout/Show.tsx': ['/app/resources/js/cart.tsx'],
            '/app/resources/js/cart.tsx': [],
            '/app/resources/js/pages/Welcome.tsx': [],
            '/app/resources/js/lazy.tsx': [],
        };
        const usage = new Map([
            ['/app/resources/js/layout.tsx', new Set(['nav.home'])],
            ['/app/resources/js/cart.tsx', new Set(['checkout.items', 'checkout.total'])],
            ['/app/resources/js/pages/Welcome.tsx', new Set(['welcome.title'])],
            ['/app/resources/js/lazy.tsx', new Set(['help.title'])],
        ]);

        const map = pageMap(
            {
                ids: () => Object.keys(imports),
                imports: (id) => imports[id] ?? [],
                isEntry: (id) => id.endsWith('app.tsx'),
            },
            usage,
            '/app/resources/js/pages',
        );

        expect(map.pages).toEqual({ 'Checkout/Show': ['checkout'], Welcome: ['welcome'] });
        expect(map.shared).toEqual(['help', 'nav']);
    });
});
