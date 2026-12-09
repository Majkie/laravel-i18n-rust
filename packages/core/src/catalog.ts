import { format } from './format.ts';
import type { Group } from './message.ts';
import type { Params, SharedLocale } from './types.ts';

export type Loader = () => Promise<{ default: Group }>;

export interface Setup {
    fallback: string;
    loaders: Record<string, Record<string, Loader>>;
    pages: Record<string, string[]> | null;
    shared: string[];
}

interface Page {
    props: Record<string, unknown>;
}

type Resolve<T> = (name: string, page: Page) => T | Promise<T>;

export function createCatalog() {
    let setup: Setup = { fallback: 'en', loaders: {}, pages: null, shared: [] };
    let current = typeof document === 'undefined' ? '' : document.documentElement.lang;
    let version = 0;
    const groups = new Map<string, Group>();
    const pending = new Map<string, Promise<void>>();
    const listeners = new Set<() => void>();

    const set = (locale: string, group: string, messages: Group) => {
        groups.set(`${locale}/${group}`, messages);
        version++;
        listeners.forEach((listener) => listener());
    };

    const fetch = (locale: string, group: string, loader: Loader): Promise<void> => {
        const id = `${locale}/${group}`;
        let request = pending.get(id);
        if (!request) {
            request = loader().then(
                (module) => set(locale, group, module.default),
                (error: unknown) => {
                    pending.delete(id);
                    throw error;
                },
            );
            pending.set(id, request);
        }

        return request;
    };

    const load = (locale: string, page?: string): Promise<void[]> => {
        const loaders = setup.loaders[locale] ?? {};
        const names =
            setup.pages && page !== undefined ? [...setup.shared, ...(setup.pages[page] ?? [])] : Object.keys(loaders);

        return Promise.all(
            names
                .filter((group) => loaders[group] && !groups.has(`${locale}/${group}`))
                .map((group) => fetch(locale, group, loaders[group])),
        );
    };

    const locale = (page?: Page): string =>
        (page?.props.i18n as SharedLocale | undefined)?.locale || current || setup.fallback;

    const translate = (locale: string, key: string, params?: Params): string => {
        const dot = key.indexOf('.');
        const message = groups.get(`${locale}/${key.slice(0, dot)}`)?.[key.slice(dot + 1)];

        return message === undefined ? key : format(message, locale, params);
    };

    const resolver =
        <T>(resolve: Resolve<T>): Resolve<T> =>
        async (name, page) => {
            const active = locale(page);
            if (typeof document !== 'undefined') {
                current = active;
                document.documentElement.lang = active;
            }
            const [component] = await Promise.all([resolve(name, page), load(active, name)]);

            return component;
        };

    const subscribe = (listener: () => void): (() => void) => {
        listeners.add(listener);
        return () => listeners.delete(listener);
    };

    const configure = (options: Setup) => {
        setup = options;
    };

    return { configure, set, load, locale, translate, resolver, subscribe, version: () => version };
}

export type Catalog = ReturnType<typeof createCatalog>;

export const i18n = createCatalog();
