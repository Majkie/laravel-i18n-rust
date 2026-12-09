import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

export type Strings = Record<string, string>;

export class Lang {
    readonly directory: string;
    readonly fallback: string;
    readonly locales: string[];
    private readonly groups: Map<string, Map<string, Strings>>;

    constructor(directory: string, fallback: string, locales: string[], groups: Map<string, Map<string, Strings>>) {
        this.directory = directory;
        this.fallback = fallback;
        this.locales = locales;
        this.groups = groups;
    }

    static read(directory: string, fallback: string, configured: string[]): Lang {
        const groups = new Map<string, Map<string, Strings>>();
        const found = existsSync(directory)
            ? readdirSync(directory).filter(
                  (entry) => entry !== 'vendor' && statSync(join(directory, entry)).isDirectory(),
              )
            : [];

        for (const locale of found) {
            const files = readdirSync(join(directory, locale)).filter(
                (file) => file.endsWith('.json') && !file.startsWith('.'),
            );
            groups.set(
                locale,
                new Map(files.map((file) => [file.slice(0, -'.json'.length), read(join(directory, locale, file))])),
            );
        }

        const locales = [...new Set([...(configured.length > 0 ? configured : found), fallback])].sort();

        return new Lang(directory, fallback, locales, groups);
    }

    reference(): Map<string, Strings> {
        return this.groups.get(this.fallback) ?? new Map();
    }

    groupNames(): string[] {
        return [...new Set(this.locales.flatMap((locale) => [...(this.groups.get(locale)?.keys() ?? [])]))].sort();
    }

    keys(): Set<string> {
        return new Set(
            [...this.reference()].flatMap(([group, strings]) => Object.keys(strings).map((key) => `${group}.${key}`)),
        );
    }

    files(locale: string, group: string): string[] {
        return [...new Set([this.fallback, locale])]
            .filter((source) => this.groups.get(source)?.has(group))
            .map((source) => join(this.directory, source, `${group}.json`));
    }

    merged(locale: string, group: string): Strings {
        return { ...this.reference().get(group), ...this.groups.get(locale)?.get(group) };
    }
}

function read(path: string): Strings {
    let contents: unknown;
    try {
        contents = JSON.parse(readFileSync(path, 'utf8'));
    } catch (error) {
        throw new Error(`${path} isn't valid JSON: ${(error as Error).message}`);
    }

    return flatten(contents, '', path, {});
}

function flatten(value: unknown, prefix: string, path: string, into: Strings): Strings {
    if (typeof value === 'string' && prefix !== '') {
        into[prefix] = value;
        return into;
    }
    if (typeof value !== 'object' || value === null || Array.isArray(value)) {
        throw new Error(`${path}: \`${prefix || '(root)'}\` must be a string or an object of strings`);
    }
    for (const [key, child] of Object.entries(value)) {
        flatten(child, prefix ? `${prefix}.${key}` : key, path, into);
    }

    return into;
}
