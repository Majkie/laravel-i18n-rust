import { describe, expect, it, vi } from 'vitest';
import { createCatalog } from '../src/catalog.ts';
import { compile } from '../src/compile.ts';

const page = (locale: string) => ({ props: { i18n: { locale, fallback: 'en', available: ['en', 'cs'] } } });

describe('catalog', () => {
    it('loads only the groups of the page being resolved, in parallel with the component', async () => {
        const catalog = createCatalog();
        const welcome = vi.fn(() => Promise.resolve({ default: { title: 'Vítejte' } }));
        const checkout = vi.fn(() =>
            Promise.resolve({ default: { items: compile(':count položka|:count položky|:count položek') } }),
        );
        catalog.configure({
            fallback: 'en',
            loaders: { cs: { welcome, checkout } },
            pages: { Welcome: ['welcome'], Checkout: ['checkout'] },
            shared: [],
        });

        const component = await catalog.resolver(() => 'component')('Welcome', page('cs'));

        expect(component).toBe('component');
        expect(welcome).toHaveBeenCalledOnce();
        expect(checkout).not.toHaveBeenCalled();
        expect(catalog.translate('cs', 'welcome.title')).toBe('Vítejte');
    });

    it('formats plurals for the locale and falls back to the key', async () => {
        const catalog = createCatalog();
        catalog.set('cs', 'checkout', { items: compile(':count položka|:count položky|:count položek') });

        expect(catalog.translate('cs', 'checkout.items', { count: 3 })).toBe('3 položky');
        expect(catalog.translate('cs', 'checkout.missing')).toBe('checkout.missing');
    });

    it('fetches a group once even when two pages ask for it at the same time', async () => {
        const catalog = createCatalog();
        const nav = vi.fn(() => Promise.resolve({ default: {} }));
        catalog.configure({ fallback: 'en', loaders: { en: { nav } }, pages: {}, shared: ['nav'] });

        await Promise.all([catalog.load('en', 'A'), catalog.load('en', 'B')]);

        expect(nav).toHaveBeenCalledOnce();
    });

    it('retries a group whose download failed', async () => {
        const catalog = createCatalog();
        const nav = vi
            .fn()
            .mockRejectedValueOnce(new Error('offline'))
            .mockResolvedValueOnce({ default: { home: 'Home' } });
        catalog.configure({ fallback: 'en', loaders: { en: { nav } }, pages: {}, shared: ['nav'] });

        await expect(catalog.load('en', 'Home')).rejects.toThrow('offline');
        await catalog.load('en', 'Home');

        expect(nav).toHaveBeenCalledTimes(2);
        expect(catalog.translate('en', 'nav.home')).toBe('Home');
    });

    it('notifies subscribers when messages change', () => {
        const catalog = createCatalog();
        const listener = vi.fn();
        const unsubscribe = catalog.subscribe(listener);

        catalog.set('en', 'nav', { home: 'Home' });
        unsubscribe();
        catalog.set('en', 'nav', { home: 'Start' });

        expect(listener).toHaveBeenCalledOnce();
        expect(catalog.version()).toBe(2);
    });

    it('reads the locale from the page props before anything else', () => {
        expect(createCatalog().locale(page('cs'))).toBe('cs');
        expect(createCatalog().locale()).toBe('en');
    });
});
