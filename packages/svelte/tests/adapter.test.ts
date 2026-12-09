import { i18n } from '@laravel-i18n/core';
import { flushSync, mount } from 'svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import Greeting from './Greeting.svelte';
import { page } from './page.svelte.ts';

const post = vi.fn();

vi.mock('@inertiajs/svelte', async () => ({
    page: (await import('./page.svelte.ts')).page,
    router: { post: (...args: unknown[]) => post(...args) },
}));

const render = () => {
    const target = document.createElement('div');
    mount(Greeting, { target });
    flushSync();
    return target;
};

describe('the Svelte adapter', () => {
    beforeEach(() => {
        page.props.i18n.locale = 'en';
        i18n.set('en', 'greeting', { hello: ['Hello, ', ['name']] });
        i18n.set('cs', 'greeting', { hello: ['Ahoj, ', ['name']] });
    });

    it('renders in the page locale and re-renders when it changes', () => {
        const target = render();
        expect(target.textContent?.trim()).toBe('Hello, Ada');

        page.props.i18n.locale = 'cs';
        flushSync();

        expect(target.textContent?.trim()).toBe('Ahoj, Ada');
        expect(target.querySelector('button')?.lang).toBe('cs');
    });

    it('re-renders when the messages change', () => {
        const target = render();

        i18n.set('en', 'greeting', { hello: ['Hi, ', ['name']] });
        flushSync();

        expect(target.textContent?.trim()).toBe('Hi, Ada');
    });

    it('switches locale through the switch route', () => {
        render().querySelector('button')?.click();

        expect(post).toHaveBeenCalledWith('/locale', { locale: 'cs' }, { preserveScroll: true, preserveState: true });
    });
});
