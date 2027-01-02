import { LocalSettingSource } from '@/model/local-setting-source';

export class LocalStorageLocalSettingSource implements LocalSettingSource {
    getItem(key: string): string | null {
        return localStorage.getItem(key);
    }

    setItem(key: string, value: string): void {
        localStorage.setItem(key, value);
    }

    removeItem(key: string): void {
        localStorage.removeItem(key);
    }
}
