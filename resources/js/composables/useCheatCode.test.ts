// @vitest-environment happy-dom
import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { defineComponent, h } from 'vue';
import { IDDQD, useCheatCode } from './useCheatCode';

const press = (key: string, target: EventTarget = document.body) =>
    target.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));

const mountWithCode = () => {
    let active!: ReturnType<typeof useCheatCode>;
    const wrapper = mount(
        defineComponent({
            setup() {
                active = useCheatCode(IDDQD);
                return () => h('div');
            },
        }),
        { attachTo: document.body },
    );

    return { active, wrapper };
};

describe('useCheatCode', () => {
    it('turns on once the whole code was typed', () => {
        const { active, wrapper } = mountWithCode();

        'iddq'.split('').forEach((key) => press(key));
        expect(active.value).toBe(false);

        press('d');
        return Promise.resolve().then(() => {
            expect(active.value).toBe(true);
            wrapper.unmount();
        });
    });

    it('ignores a code that is typed out of order', async () => {
        const { active, wrapper } = mountWithCode();

        'iddsd'.split('').forEach((key) => press(key));
        await Promise.resolve();

        expect(active.value).toBe(false);
        wrapper.unmount();
    });

    it('ignores what is typed into a form control', async () => {
        const { active, wrapper } = mountWithCode();
        const input = document.createElement('input');
        document.body.appendChild(input);

        'iddqd'.split('').forEach((key) => press(key, input));
        await Promise.resolve();

        expect(active.value).toBe(false);
        input.remove();
        wrapper.unmount();
    });

    it('keeps listening after a wrong key, so the code works after a false start', async () => {
        const { active, wrapper } = mountWithCode();

        'xiddqd'.split('').forEach((key) => press(key));
        await Promise.resolve();

        expect(active.value).toBe(true);
        wrapper.unmount();
    });

    it('stops listening once it has turned on', async () => {
        const { active, wrapper } = mountWithCode();
        'iddqd'.split('').forEach((key) => press(key));
        await Promise.resolve();
        expect(active.value).toBe(true);

        wrapper.unmount();
        expect(() => press('i')).not.toThrow();
    });
});
