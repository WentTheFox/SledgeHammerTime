<script setup lang="ts">
import { DateTimeLibraryValue } from '@/classes/DateTimeLibraryValue';
import TimestampCard from '@/Components/home/TimestampCard.vue';
import { clientHydrated } from '@/composables/useClientHydrated';
import { dateTimeLibraryInject, timestampInject, timeSyncInject } from '@/injection-keys';
import { TimezoneSelection, TimeZoneSelectionType } from '@/model/timezone-selection';
import { convertTimeZoneSelectionToString, normalizeTimeString } from '@/utils/time';
import { usePage } from '@inertiajs/vue3';
import { computed, inject, nextTick, onMounted, provide, readonly, Ref, ref } from 'vue';

const props = defineProps<{
    initialDate?: string;
    initialTime?: string;
    initialTimestamp?: number;
}>();

const dtl = inject(dateTimeLibraryInject);
const timeSync = inject(timeSyncInject);
const page = usePage();

// The initial state comes from the `t` and `tz` query parameters
const routeParams = computed(() => Object.fromEntries(new URLSearchParams(page.url.split('?')[1] ?? '')));

const defaultUnixTimestamp = computed(() => {
    const tParam = routeParams.value.t;
    const locked = typeof tParam !== 'undefined' && !isNaN(Number(tParam));
    return locked ? tParam : null;
});
const defaultTimezone = computed(() => {
    const tzParam = routeParams.value.tz;
    return typeof tzParam !== 'undefined' ? tzParam : defaultUnixTimestamp.value !== null ? 'Etc/UTC' : undefined;
});

// The server does not know the visitor's time zone: the first client render has to match it, mounting switches to theirs
const currentTimezone: Ref<TimezoneSelection> = ref({ type: TimeZoneSelectionType.OFFSET, hours: 0, minutes: 0 });
const dateString = ref(props.initialDate ?? '');
const timeString = ref(props.initialTime ?? '');
const nlpDate = ref<DateTimeLibraryValue | null>(null);
const dateTimeSelectionChanged = ref(false);

const currentTimestampDirect = computed(
    (): DateTimeLibraryValue | null =>
        dtl?.value.getValueForIsoZonedDateTime(dateString.value, timeString.value, currentTimezone.value) ?? null,
);
const currentTimestamp = computed(
    (): DateTimeLibraryValue | null => (nlpDate.value as DateTimeLibraryValue | null) ?? currentTimestampDirect.value,
);
const isLocked = computed(() => defaultUnixTimestamp.value !== null);
// The links only get the timestamp and timezone once the client has taken over, so the server render does not depend on them
const lockedTimestampUrl = computed(() => {
    if (!clientHydrated.value) return '/';
    const params = new URLSearchParams();
    params.set('t', String(currentTimestamp.value?.getUnixSeconds()));
    params.set('tz', convertTimeZoneSelectionToString(currentTimezone.value));
    return `/?${params}`;
});
const unlockedTimestampUrl = computed(() => {
    if (!clientHydrated.value) return '/';
    const params = new URLSearchParams();
    params.set('tz', convertTimeZoneSelectionToString(currentTimezone.value));
    return `/?${params}`;
});

const changeDateString = (value: string) => {
    if (!dateTimeSelectionChanged.value) {
        dateTimeSelectionChanged.value = true;
    }
    dateString.value = value;
};
const changeTimeString = (value: string) => {
    if (!dateTimeSelectionChanged.value) {
        dateTimeSelectionChanged.value = true;
    }
    timeString.value = normalizeTimeString(value);
};
const changeDateTimeString = (value: string) => {
    if (!dateTimeSelectionChanged.value) {
        dateTimeSelectionChanged.value = true;
    }
    const [newDateString, newTimeString] = value.split(/[ T]/);
    dateString.value = newDateString;
    timeString.value = normalizeTimeString(newTimeString);
};
const changeTimezone = (value: TimezoneSelection) => {
    currentTimezone.value = value;
};
const setCurrentTime = () => {
    if (!dtl?.value) {
        console.error('setCurrentTime: dtl missing');
        return;
    }
    const [newDateString, newTimeString] = dtl.value.getInitialDateTime(currentTimezone.value);
    changeDateString(newDateString);
    changeTimeString(newTimeString);
};
/**
 * Keeps the locked date & time for after the unlock link navigates away
 */
const unlock = () => {
    backupLastTime([dateString.value, timeString.value]);
};
const backupSessionStorageKey = 'lockedDateTime';
const backupLastTime = (value: [string, string]) => {
    sessionStorage.setItem(backupSessionStorageKey, value.join('T'));
};
const restoreLastTime = () => {
    const backupValue = sessionStorage.getItem(backupSessionStorageKey);
    if (!backupValue) return null;
    sessionStorage.removeItem(backupSessionStorageKey);
    return backupValue.split('T');
};
const refresh = () => {
    if (dateTimeSelectionChanged.value) return;
    [dateString.value, timeString.value] = restoreLastTime() ??
        dtl?.value.getDefaultInitialDateTime(currentTimezone.value, defaultUnixTimestamp.value) ?? ['', ''];
};
const setNlpDate = (date: Date | null) => {
    nlpDate.value = (date && dtl?.value.fromIsoString(date.toISOString())) || null;
};

provide(timestampInject, {
    currentTimestamp,
    currentTimestampDirect,
    setNlpDate,
    isLocked,
    lockedTimestampUrl,
    unlockedTimestampUrl,
    currentDate: readonly(dateString),
    currentTime: readonly(timeString),
    currentTimezone,
    changeDateString,
    changeTimeString,
    changeDateTimeString,
    changeTimezone,
    setCurrentTime,
    unlock,
});

const handleTimeSync = async () => {
    if (import.meta.env.SSR) return;
    await nextTick();
    await timeSync?.syncTime();
    await nextTick();
    refresh();
};
onMounted(() => {
    const timezone = dtl?.value.getDefaultInitialTimezoneSelection(defaultTimezone.value);
    if (dtl?.value && timezone) {
        currentTimezone.value = timezone;
        // The same moment, written in the new time zone, until the clock is synced
        const timestamp = defaultUnixTimestamp.value ?? props.initialTimestamp?.toString();
        [dateString.value, timeString.value] = dtl.value.getDefaultInitialDateTime(timezone, timestamp);
    }
    handleTimeSync();
});
</script>

<template>
    <TimestampCard />
</template>
