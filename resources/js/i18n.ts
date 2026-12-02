import { usePage } from '@inertiajs/vue3';
import { IntlMessageFormat } from 'intl-messageformat';

export interface Messages {
    [key: string]: string | Messages;
}

interface TranslationProps {
    locale: string;
    translations: Messages;
    [key: string]: unknown;
}

export type Values = Record<string, string | number>;

type TagHandler<T> = (tag: string, chunks: Array<string | T>) => string | T | Array<string | T>;

const formatters = new Map<string, IntlMessageFormat>();

/** Formats an ICU message whose `<tag>...</tag>` pairs are rendered by `handleTag`, falling back to the raw message. */
export function formatRich<T>(
    locale: string,
    message: string,
    values: Values,
    handleTag: TagHandler<T>,
): Array<string | T> {
    const tags = Object.fromEntries(
        [...message.matchAll(/<([A-Za-z][\w.-]*)>/g)].map(([, tag]) => [
            tag,
            (chunks: Array<string | T>) => handleTag(tag, chunks),
        ]),
    );

    try {
        const result = formatter(locale, message).format<T>({ ...values, ...tags });

        return Array.isArray(result) ? result : [result];
    } catch {
        return [message];
    }
}

/** Formats an ICU message as plain text, keeping the content of any tags. */
export function formatText(locale: string, message: string, values: Values = {}): string {
    return formatRich<string>(locale, message, values, (_, chunks) => chunks).join('');
}

export function useTranslation() {
    const page = usePage<TranslationProps>();

    function message(key: string): string | undefined {
        const found = key
            .split('.')
            .reduce<string | Messages | undefined>(
                (node, segment) => (typeof node === 'object' ? node[segment] : undefined),
                page.props.translations,
            );

        return typeof found === 'string' ? found : undefined;
    }

    function t(key: string, values: Values = {}): string {
        const found = message(key);

        return found === undefined ? key : formatText(page.props.locale, found, values);
    }

    return { t, message, locale: () => page.props.locale };
}

function formatter(locale: string, message: string): IntlMessageFormat {
    const cacheKey = `${locale}\0${message}`;
    let cached = formatters.get(cacheKey);

    if (!cached) {
        cached = new IntlMessageFormat(message, locale.replace('_', '-'));
        formatters.set(cacheKey, cached);
    }

    return cached;
}
