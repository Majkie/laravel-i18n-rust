import { i18n } from '@laravel-i18n/core';
import { createContext, act, useContext } from 'react';
import { createRoot } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { useLocales, useT } from '../src/index.ts';

const PageContext = createContext({ props: {} as Record<string, unknown> });
const post = vi.fn();

vi.mock('@inertiajs/react', () => ({
    usePage: () => useContext(PageContext),
    router: { post: (...args: unknown[]) => post(...args) },
}));

const page = (locale: string) => ({ props: { i18n: { locale, fallback: 'en', available: ['cs', 'en'] } } });

function Greeting() {
    const t = useT();
    const { locale, switchTo } = useLocales();

    return (
        <button type="button" lang={locale} onClick={() => switchTo('cs')}>
            {t('greeting.hello', { name: 'Ada' })}
        </button>
    );
}

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

describe('the React adapter', () => {
    let container: HTMLDivElement;
    let root: ReturnType<typeof createRoot>;

    const render = (locale: string) =>
        act(() =>
            root.render(
                <PageContext.Provider value={page(locale)}>
                    <Greeting />
                </PageContext.Provider>,
            ),
        );

    beforeEach(() => {
        i18n.set('en', 'greeting', { hello: ['Hello, ', ['name']] });
        i18n.set('cs', 'greeting', { hello: ['Ahoj, ', ['name']] });
        container = document.createElement('div');
        root = createRoot(container);
    });

    afterEach(() => act(() => root.unmount()));

    it('renders in the page locale and re-renders when it changes', () => {
        render('en');
        expect(container.textContent).toBe('Hello, Ada');

        render('cs');
        expect(container.textContent).toBe('Ahoj, Ada');
        expect(container.querySelector('button')?.lang).toBe('cs');
    });

    it('re-renders when the messages change', () => {
        render('en');
        act(() => {
            i18n.set('en', 'greeting', { hello: ['Hi, ', ['name']] });
        });

        expect(container.textContent).toBe('Hi, Ada');
    });

    it('switches locale through the switch route', () => {
        render('en');
        act(() => {
            container.querySelector('button')?.click();
        });

        expect(post).toHaveBeenCalledWith('/locale', { locale: 'cs' }, { preserveScroll: true, preserveState: true });
    });
});
