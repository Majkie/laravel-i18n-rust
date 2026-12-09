import { i18n } from '@laravel-i18n/core';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { createApp, defineComponent, h, nextTick, reactive } from 'vue';
import { useLocales, useT } from '../src/index.ts';

const page = reactive({ props: { i18n: { locale: 'en', fallback: 'en', available: ['cs', 'en'] } } });
const post = vi.fn();

vi.mock('@inertiajs/vue3', () => ({
    usePage: () => page,
    router: { post: (...args: unknown[]) => post(...args) },
}));

const Greeting = defineComponent(() => {
    const t = useT();
    const { locale, switchTo } = useLocales();

    return () =>
        h('button', { lang: locale.value, onClick: () => switchTo('cs') }, t('greeting.hello', { name: 'Ada' }));
});

const mount = () => {
    const container = document.createElement('div');
    createApp(Greeting).mount(container);
    return container;
};

describe('the Vue adapter', () => {
    beforeEach(() => {
        page.props.i18n.locale = 'en';
        i18n.set('en', 'greeting', { hello: ['Hello, ', ['name']] });
        i18n.set('cs', 'greeting', { hello: ['Ahoj, ', ['name']] });
    });

    it('renders in the page locale and re-renders when it changes', async () => {
        const container = mount();
        expect(container.textContent).toBe('Hello, Ada');

        page.props.i18n.locale = 'cs';
        await nextTick();

        expect(container.textContent).toBe('Ahoj, Ada');
        expect(container.querySelector('button')?.lang).toBe('cs');
    });

    it('re-renders when the messages change', async () => {
        const container = mount();

        i18n.set('en', 'greeting', { hello: ['Hi, ', ['name']] });
        await nextTick();

        expect(container.textContent).toBe('Hi, Ada');
    });

    it('switches locale through the switch route', () => {
        mount().querySelector('button')?.click();

        expect(post).toHaveBeenCalledWith('/locale', { locale: 'cs' }, { preserveScroll: true, preserveState: true });
    });
});
