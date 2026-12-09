import { describe, expect, it } from 'vitest';
import { scan } from '../src/usage.ts';

describe('scan', () => {
    const known = new Set(['nav.home', 'checkout.items', 'status.pending']);

    it('collects literal keys in any quote style', () => {
        const code = `t('nav.home'); t("checkout.items"); t(\`status.pending\`); t('other.key'); "nav.homepage"`;

        expect(scan(code, known).keys).toEqual(['nav.home', 'checkout.items', 'status.pending']);
    });

    it('reports the prefix of a dynamic key', () => {
        expect(scan('t(`status.${state}`)', known).dynamic).toEqual(['status.']);
    });
});
