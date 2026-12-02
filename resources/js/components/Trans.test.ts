import { renderToString } from '@vue/server-renderer';
import { describe, expect, it, vi } from 'vite-plus/test';
import { createSSRApp, h } from 'vue';
import Trans from './Trans';

const translations = {
    test: {
        afterText: 'We do this (<t1>GDPR Article 6(1)(f)</t1>).',
        atStart: '<t0></t0> operates the site',
        reordered: '<t1>GDPR Article 6(1)(f)</t1> is why we do this.',
        adjacent: '<t0></t0>–<t2></t2>',
        withValue: 'Hello <t1>{name}</t1>',
        plural: '{count, plural, one {<t1>#</t1> day} other {<t1>#</t1> days}}',
        broken: 'Unclosed <t1>tag',
    },
};

vi.mock('@inertiajs/vue3', () => ({
    usePage: () => ({ props: { locale: 'en', translations } }),
}));

const render = (key: string, slots: Record<string, (props: { text: string }) => unknown> = {}, values = {}) =>
    renderToString(createSSRApp({ render: () => h(Trans, { i18nKey: key, values }, slots) }));

const link = ({ text }: { text: string }) => h('a', { href: '#x' }, text);

describe('Trans', () => {
    it('fills a tag after leading text from the slot of the same name', async () => {
        const html = await render('test.afterText', { t1: link });

        expect(html).toContain('We do this (');
        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a>');
        expect(html).toContain(').');
    });

    it('fills an empty tag at the very start of the string', async () => {
        const html = await render('test.atStart', { t0: () => h('b', 'Developer') });

        expect(html).toContain('<b>Developer</b>');
        expect(html).toContain(' operates the site');
    });

    it('does not depend on where a tag sits in the string', async () => {
        const html = await render('test.reordered', { t1: link });

        expect(html).toContain('<a href="#x">GDPR Article 6(1)(f)</a> is why we do this.');
    });

    it('fills adjacent tags separately', async () => {
        const html = await render('test.adjacent', { t0: () => h('i', 'A'), t2: () => h('u', 'B') });

        expect(html).toContain('<i>A</i>');
        expect(html).toContain('<u>B</u>');
    });

    it('formats values inside a tag', async () => {
        const html = await render('test.withValue', { t1: link }, { name: 'Ann' });

        expect(html).toContain('<a href="#x">Ann</a>');
    });

    it('works inside a plural', async () => {
        expect(await render('test.plural', { t1: link }, { count: 1 })).toContain('<a href="#x">1</a> day');
        expect(await render('test.plural', { t1: link }, { count: 3 })).toContain('<a href="#x">3</a> days');
    });

    it('renders the text of a tag that has no slot', async () => {
        expect(await render('test.afterText')).toContain('We do this (GDPR Article 6(1)(f)).');
    });

    it('renders the raw message when it cannot be parsed', async () => {
        expect(await render('test.broken')).toContain('Unclosed &lt;t1&gt;tag');
    });

    it('renders the key for a missing translation', async () => {
        expect(await render('test.missing')).toContain('test.missing');
    });
});
