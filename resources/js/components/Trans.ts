import { Fragment, type PropType, type VNodeChild, defineComponent, h } from 'vue';
import { type Values, formatRich, useTranslation } from '../i18n';

/**
 * Renders a translation whose `<tag>text</tag>` pairs are filled by slots of the same name:
 *
 *     <Trans i18n-key="profile.intro">
 *         <template #t1="{ text }"><a href="/settings">{{ text }}</a></template>
 *     </Trans>
 *
 * A tag without a slot renders its text. A slot receives `text` (the tag's content as a string) and `chunks`
 * (the rendered content, which may include nested tags).
 */
export default defineComponent({
    name: 'Trans',
    props: {
        i18nKey: { type: String, required: true },
        values: { type: Object as PropType<Values>, default: () => ({}) },
    },
    setup(props, { slots }) {
        const { message, locale } = useTranslation();

        return () => {
            const text = message(props.i18nKey);

            if (text === undefined) {
                return props.i18nKey;
            }

            return h(
                Fragment,
                formatRich<VNodeChild>(locale(), text, props.values, (tag, chunks) => {
                    const slot = slots[tag];

                    return slot
                        ? (slot({
                              text: chunks.filter((chunk) => typeof chunk === 'string').join(''),
                              chunks,
                          }) as VNodeChild[])
                        : chunks;
                }),
            );
        };
    },
});
