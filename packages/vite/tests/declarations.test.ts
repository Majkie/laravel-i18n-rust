import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { declarations } from '../src/declarations.ts';
import { Lang } from '../src/lang.ts';

const fixtures = fileURLToPath(new URL('../../../crates/laravel-i18n/fixtures/', import.meta.url));

describe('declarations', () => {
    it('match the shared fixture that lang:types also produces', () => {
        const lang = Lang.read(`${fixtures}lang`, 'en', []);

        expect(declarations(lang)).toBe(readFileSync(`${fixtures}declarations.d.ts`, 'utf8'));
    });
});
