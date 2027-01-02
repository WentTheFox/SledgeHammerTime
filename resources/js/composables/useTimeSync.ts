import { DateTimeLibrary } from '@/classes/DateTimeLibrary';
import { DateTimeLibraryValue } from '@/classes/DateTimeLibraryValue';
import { calculateNtpOffset } from '@/utils/time';
import { computed, ComputedRef, DeepReadonly, ref } from 'vue';

export const useTimeSync = (apiEndpoint: string, dtl: DeepReadonly<ComputedRef<DateTimeLibrary>>) => {
    const t0 = ref<DateTimeLibraryValue | null>(null);
    const t1 = ref<DateTimeLibraryValue | null>(null);
    const t2 = ref<DateTimeLibraryValue | null>(null);
    const t3 = ref<DateTimeLibraryValue | null>(null);

    const ntpOffsetMs = ref<number>(NaN);

    const syncing = computed(() => isNaN(ntpOffsetMs.value));

    const syncTime = async () => {
        // Skip during SSR
        if (import.meta.env.SSR) return;

        ntpOffsetMs.value = NaN;
        let newT1: number, newT2: number;
        const newT0 = Date.now();
        const result = await fetch(apiEndpoint);
        const newT3 = Date.now();
        if (result.status !== 200) {
            console.error(`Sync failed (HTTP ${result.status})`);
            return;
        }

        const data: unknown = await result.json();
        if (typeof data !== 'object' || data === null) {
            console.error('Unexpected response data', data);
            return;
        }
        if ('requestTs' in data && typeof data.requestTs === 'number') {
            newT1 = data.requestTs;
        } else {
            console.error(`requestTs missing from response data`, data);
            return;
        }
        if ('responseTs' in data && typeof data.responseTs === 'number') {
            newT2 = data.responseTs;
        } else {
            console.error(`responseTs missing from response data`, data);
            return;
        }

        ntpOffsetMs.value = calculateNtpOffset(newT0, newT1, newT2, newT3);
        t0.value = dtl.value.fromTimestampMsUtc(newT0);
        t1.value = dtl.value.fromTimestampMsUtc(newT1);
        t2.value = dtl.value.fromTimestampMsUtc(newT2);
        t3.value = dtl.value.fromTimestampMsUtc(newT3);
    };

    return { syncTime, syncing, t0, t1, t2, t3, ntpOffsetMs };
};
