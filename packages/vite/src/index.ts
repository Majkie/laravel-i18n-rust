import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve, sep } from 'node:path';
import { compile } from '@laravel-i18n/core/compile';
import MagicString from 'magic-string';
import { loadEnv, type Plugin, type ResolvedConfig } from 'vite';
import { declarations } from './declarations.ts';
import { Lang } from './lang.ts';
import {
    ENTRY,
    entryModule,
    groupModule,
    groupPlaceholder,
    parseGroupId,
    PLACEHOLDER_PATTERN,
    RESOLVED_ENTRY,
} from './modules.ts';
import { type PageMap, pageMap } from './pages.ts';
import { wrapResolver } from './resolver.ts';
import { groupOf, scan } from './usage.ts';

export interface Options {
    lang?: string;
    pages?: string;
    types?: string | false;
    include?: string[];
    manifest?: string;
}

const sources = /\.(m?[jt]sx?|vue|svelte)$/;

export default function i18n(options: Options = {}): Plugin[] {
    let config: ResolvedConfig;
    let directory: string;
    let fallback: string;
    let configured: string[];
    let lang: Lang;
    let known = new Set<string>();
    let map: PageMap = { pages: {}, shared: [] };
    const usage = new Map<string, Set<string>>();
    let usedKeys = new Set<string>();
    const include = options.include ?? [];

    const isBuild = () => config.command === 'build';

    const reload = () => {
        lang = Lang.read(directory, fallback, configured);
        known = lang.keys();
        writeDeclarations();
    };

    const writeDeclarations = () => {
        if (options.types === false) {
            return;
        }
        const path = resolve(config.root, options.types ?? 'resources/js/types/i18n.d.ts');
        const contents = declarations(lang);
        if (readOrEmpty(path) !== contents) {
            mkdirSync(dirname(path), { recursive: true });
            writeFileSync(path, contents);
        }
    };

    const used = (key: string) => usedKeys.has(key) || include.some((prefix) => key.startsWith(prefix));

    const messages = (locale: string, group: string, treeShake: boolean): string => {
        const compiled = Object.entries(lang.merged(locale, group))
            .filter(([key]) => !treeShake || used(`${group}.${key}`))
            .map(([key, source]) => [key, compile(source)]);

        return JSON.stringify(Object.fromEntries(compiled));
    };

    let refreshed = 0;
    let structural = false;

    const refresh = (timestamp: number) => {
        if (refreshed === timestamp) {
            return;
        }
        refreshed = timestamp;
        const before = JSON.stringify([lang.locales, lang.groupNames()]);
        try {
            reload();
        } catch (error) {
            config.logger.error(`[laravel-i18n] ${(error as Error).message}`);
            return;
        }
        structural = before !== JSON.stringify([lang.locales, lang.groupNames()]);
    };

    return [
        {
            name: 'laravel-i18n',
            enforce: 'pre',

            configResolved(resolved) {
                config = resolved;
                const env = loadEnv(config.mode, config.envDir || config.root, 'APP_');
                directory = resolve(config.root, options.lang ?? 'lang');
                fallback = env.APP_FALLBACK_LOCALE || 'en';
                configured = (env.APP_LOCALES ?? '')
                    .split(',')
                    .map((locale) => locale.trim())
                    .filter(Boolean);
            },

            buildStart() {
                usage.clear();
                reload();
            },

            hotUpdate({ file, timestamp, modules }) {
                if (!file.startsWith(directory + sep) || !file.endsWith('.json')) {
                    return;
                }
                refresh(timestamp);
                if (!structural) {
                    return modules;
                }

                const entry = this.environment.moduleGraph.getModuleById(RESOLVED_ENTRY);
                if (entry) {
                    this.environment.moduleGraph.invalidateModule(entry);
                }
                this.environment.hot.send({ type: 'full-reload' });

                return [];
            },

            resolveId(id) {
                if (id === ENTRY) {
                    return RESOLVED_ENTRY;
                }
                return parseGroupId(id) ? '\0' + id : null;
            },

            load(id, loadOptions) {
                const ssr = Boolean(loadOptions?.ssr);
                if (id === RESOLVED_ENTRY) {
                    return entryModule(lang, ssr ? 'ssr' : isBuild() ? 'build' : 'dev');
                }

                const group = id.startsWith('\0') ? parseGroupId(id) : null;
                if (!group) {
                    return null;
                }
                lang.files(group.locale, group.group).forEach((file) => this.addWatchFile(file));
                if (isBuild() && !ssr) {
                    return groupModule(group.locale, group.group, groupPlaceholder(group.locale, group.group), false);
                }

                return groupModule(group.locale, group.group, messages(group.locale, group.group, false), !isBuild());
            },

            transform(code, id, transformOptions) {
                if (!isBuild() || transformOptions?.ssr || id.startsWith('\0') || id.includes('/node_modules/')) {
                    return null;
                }
                if (!sources.test(id.split('?')[0])) {
                    return null;
                }

                const found = scan(code, known);
                if (found.keys.length > 0) {
                    usage.set(id, new Set(found.keys));
                }
                for (const prefix of found.dynamic) {
                    if (
                        !lang.reference().has(groupOf(prefix)) ||
                        include.some((included) => prefix.startsWith(included))
                    ) {
                        continue;
                    }
                    this.warn(
                        `the dynamic key \`${prefix}\${…}\` in ${id} can't be tree-shaken: add '${prefix}' to the plugin's \`include\` option`,
                    );
                }

                return null;
            },

            buildEnd() {
                if (!isBuild() || this.environment.config.consumer === 'server') {
                    return;
                }
                usedKeys = new Set([...usage.values()].flatMap((keys) => [...keys]));
                map = pageMap(
                    {
                        ids: () => this.getModuleIds(),
                        imports: (id) => this.getModuleInfo(id)?.importedIds ?? [],
                        isEntry: (id) => this.getModuleInfo(id)?.isEntry ?? false,
                    },
                    usage,
                    resolve(config.root, options.pages ?? 'resources/js/pages'),
                );
            },

            renderChunk(code) {
                if (!code.includes('@@i18n')) {
                    return null;
                }

                const output = new MagicString(code);
                for (const match of code.matchAll(PLACEHOLDER_PATTERN)) {
                    const json = match[2] ? messages(match[2], match[3], true) : JSON.stringify(map);
                    output.overwrite(match.index, match.index + match[0].length, JSON.stringify(json));
                }

                return { code: output.toString(), map: output.generateMap({ hires: true }) };
            },

            generateBundle(_, bundle) {
                if (this.environment.config.consumer === 'server') {
                    return;
                }
                const chunks: Record<string, Record<string, string>> = {};
                for (const file of Object.values(bundle)) {
                    const group =
                        file.type === 'chunk' && file.facadeModuleId ? parseGroupId(file.facadeModuleId) : null;
                    if (group) {
                        (chunks[group.locale] ??= {})[group.group] = file.fileName;
                    }
                }
                this.emitFile({
                    type: 'asset',
                    fileName: options.manifest ?? 'i18n.json',
                    source: JSON.stringify({ ...map, chunks }, null, 4),
                });
            },
        },
        {
            name: 'laravel-i18n:resolver',
            enforce: 'post',

            transform(code, id) {
                if (id.startsWith('\0') || id.includes('/node_modules/') || !code.includes('createInertiaApp')) {
                    return null;
                }

                const output = wrapResolver(code, this.parse(code));
                if (!output) {
                    return null;
                }

                return { code: output.toString(), map: output.generateMap({ hires: true }) };
            },
        },
    ];
}

function readOrEmpty(path: string): string {
    try {
        return readFileSync(path, 'utf8');
    } catch {
        return '';
    }
}

export { declarations } from './declarations.ts';
export { Lang } from './lang.ts';
