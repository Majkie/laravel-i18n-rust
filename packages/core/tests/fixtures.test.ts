import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { compile } from '../src/compile.ts';
import { format } from '../src/format.ts';

interface Case {
    description: string;
    locale: string;
    message: string;
    parameters: Record<string, string | number>;
    expected: string;
}

const cases: Case[] = JSON.parse(
    readFileSync(new URL('../../../crates/laravel-i18n/fixtures/messages.json', import.meta.url), 'utf8'),
);

describe('the shared conformance fixtures', () => {
    it.each(cases.map((testCase) => [testCase.description, testCase] as const))('%s', (_, testCase) => {
        expect(format(compile(testCase.message), testCase.locale, testCase.parameters)).toBe(testCase.expected);
    });
});
