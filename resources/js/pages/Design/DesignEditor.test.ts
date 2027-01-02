// @vitest-environment happy-dom
import { mount } from '@vue/test-utils';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { isJsUnavailableInject } from '@/injection-keys';
import { nextTick, ref } from 'vue';
import DesignEditor from './DesignEditor.vue';

vi.mock('@inertiajs/vue3', async (importOriginal) => ({
    ...(await importOriginal<typeof import('@inertiajs/vue3')>()),
    usePage: () => ({ props: { appUrl: 'https://hammertime.example', languageRoutes: { en: 'en' } } }),
}));
vi.mock('@went.tf/laravel-rust-i18n/inertia/vue', () => ({
    Trans: { props: ['i18nKey'], template: '<span class="trans">{{ i18nKey }}</span>' },
    useTranslation: () => ({ t: (key: string) => key, tag: () => 'en' }),
}));

const variables: Record<string, string> = {
    '--ht-color-card-light': '#ffffff',
    '--ht-color-card-dark': '#202020',
    '--ht-radius-box': '6px',
    '--ht-motion-speed': '0.25',
};

const mountEditor = () =>
    mount(DesignEditor, {
        global: { mocks: { $t: (key: string) => key }, provide: { [isJsUnavailableInject as symbol]: ref(false) } },
        attachTo: document.body,
    });

describe('DesignEditor', () => {
    beforeEach(() => {
        Object.entries(variables).forEach(([name, value]) => document.documentElement.style.setProperty(name, value));
    });

    afterEach(() => {
        Object.keys(variables).forEach((name) => document.documentElement.style.removeProperty(name));
        document.body.innerHTML = '';
    });

    it('lists the design variables of the page, pairing the light and dark colors', async () => {
        const wrapper = mountEditor();
        await nextTick();
        const names = wrapper.findAll('tbody tr').map((row) => row.text());

        expect(wrapper.text()).toContain('global.designEditor.title');
        expect(names.some((text) => text.includes('--ht-color-card') && !text.includes('--ht-color-card-light'))).toBe(
            true,
        );
        expect(names.some((text) => text.includes('--ht-radius-box'))).toBe(true);
        expect(names.some((text) => text.includes('--ht-motion-speed'))).toBe(true);
    });

    it('exports the variables as a UserStyle for the site', async () => {
        const blobs: Blob[] = [];
        URL.createObjectURL = vi.fn((blob: Blob) => {
            blobs.push(blob);
            return 'blob:fake';
        });
        const wrapper = mountEditor();
        await nextTick();

        const exportButton = wrapper.findAll('button').find((button) => button.text().includes('designEditor.export'));
        await exportButton!.trigger('click');

        const style = await blobs[0].text();
        expect(style).toContain('@-moz-document url-prefix("https://hammertime.example/")');
        expect(style).toContain('--ht-color-card-light: #ffffff;');
        expect(style).toContain('--ht-color-card-dark: #202020;');
        expect(style).toContain('--ht-radius-box: 6px;');
    });
});
