import { route } from '@/utils/route';

/** Asks for a ticket and posts it to the other site, which signs this person in there. False when that was not possible. */
export const postToOtherSite = async (path: string): Promise<boolean> => {
    const token = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/)?.[1];

    try {
        const response = await fetch(route('site_switch.store'), {
            method: 'POST',
            headers: {
                'content-type': 'application/json',
                accept: 'application/json',
                ...(token ? { 'x-xsrf-token': decodeURIComponent(token) } : {}),
            },
            body: JSON.stringify({ path }),
        });
        if (!response.ok) return false;

        const { url, ticket } = (await response.json()) as { url: string; ticket: string };
        const form = document.createElement('form');
        form.method = 'post';
        form.action = url;
        const input = document.createElement('input');
        input.type = 'hidden';
        input.name = 'ticket';
        input.value = ticket;
        form.append(input);
        document.body.append(form);
        form.submit();

        return true;
    } catch (error) {
        console.warn('Could not sign in on the other site', error);

        return false;
    }
};
