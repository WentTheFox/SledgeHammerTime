import type { LocalSettingSource } from '@/model/local-setting-source';
import { route } from '@/utils/route';

/** The settings the server keeps in its cookie */
const SERVER_SETTINGS = [
    'combined-inputs',
    'custom-date-input',
    'custom-time-input',
    'first-day-of-week',
    'flat-ui',
    'hide-how-to',
    'hour-cycle',
    'light-theme',
    'local-format-order',
    'local-hidden-formats',
    'privacy-notice-dismissed-at',
    'nlp-input',
    'sidebar-right',
    'timezone-sticky-headers',
];

const xsrfToken = (): string | null => {
    const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]*)/);

    return match ? decodeURIComponent(match[1]) : null;
};

/**
 * Keeps the settings in local storage and copies every change to the server, which saves them in a cookie. The server needs
 * the theme to render the page in it, so it does not flash the wrong one.
 */
export class CookieLocalSettingSource implements LocalSettingSource {
    private stagedSettings: Record<string, string | null> = {};
    private writeTimer: ReturnType<typeof setTimeout> | null = null;
    private readonly writeThrottleMs = 200;
    private synced = false;

    constructor(private readonly storage: LocalSettingSource) {}

    getItem(key: string): string | null {
        void this.syncOnce();

        return this.storage.getItem(key);
    }

    setItem(key: string, value: string): void {
        this.storage.setItem(key, value);
        this.stage(key, value);
    }

    removeItem(key: string): void {
        this.storage.removeItem(key);
        this.stage(key, null);
    }

    /** Settings saved in this browser before the server kept any are sent to it, so the theme is right from the next visit */
    private async syncOnce(): Promise<void> {
        if (this.synced || typeof document === 'undefined') return;
        this.synced = true;

        try {
            const response = await fetch(route('local_settings.show'), { headers: { accept: 'application/json' } });
            if (!response.ok) return;

            const onServer = (await response.json()) as Record<string, string>;
            for (const key of SERVER_SETTINGS) {
                const local = this.storage.getItem(key);
                if (local !== null && !(key in onServer) && !(key in this.stagedSettings)) {
                    this.stage(key, local);
                }
            }
        } catch (error) {
            console.warn('Could not compare the settings with the server', error);
        }
    }

    private stage(key: string, value: string | null): void {
        this.stagedSettings[key] = value;
        if (this.writeTimer) return;

        this.writeTimer = setTimeout(() => {
            this.writeTimer = null;
            void this.write();
        }, this.writeThrottleMs);
    }

    /** Changes made close together go out in one request */
    private async write(): Promise<void> {
        const changes = this.stagedSettings;
        this.stagedSettings = {};
        if (Object.keys(changes).length === 0) return;

        const token = xsrfToken();
        try {
            const response = await fetch(route('local_settings.store'), {
                method: 'POST',
                headers: {
                    'content-type': 'application/json',
                    accept: 'application/json',
                    ...(token ? { 'x-xsrf-token': token } : {}),
                },
                body: JSON.stringify(changes),
            });
            if (!response.ok) {
                console.warn('The server did not accept the settings', response.status);
            }
        } catch (error) {
            // The settings are in local storage either way
            console.warn('Could not save the settings on the server', error);
        }
    }
}
