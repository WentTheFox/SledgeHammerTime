// The pages that exist in every language, so switching language can stay on them
const translatedPages = new Set(['settings', 'profile', 'legal', 'add-bot']);

/**
 * Where the page the visitor is on lives in another language: `/de/settings` and `/settings` become `/fr/settings`.
 * A page that is not translated leads to the language's home page.
 */
export const pathInLanguage = (
    currentUrl: string,
    languageRoutes: Record<string, string>,
    segment: string | undefined,
): string => {
    const [first, ...rest] = currentUrl.split('?')[0].split('/').filter(Boolean);
    const languageSegments = new Set(Object.values(languageRoutes));
    const pathSegments = first && languageSegments.has(first) ? rest : first ? [first, ...rest] : [];
    const page = translatedPages.has(pathSegments[0]) ? pathSegments.join('/') : '';

    return `/${[segment, page].filter(Boolean).join('/')}`;
};
