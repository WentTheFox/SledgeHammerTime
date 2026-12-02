import { route } from '@/utils/route';
import { DateFnsDTL } from '@/classes/DateFnsDTL';
import { DateTimeLibrary } from '@/classes/DateTimeLibrary';
import { useTimeSync } from '@/composables/useTimeSync';
import { computed } from 'vue';

export const useDateTimeLibrary = (ntpEndpoint = route('api.ntp')) => {
    const dateTimeLibrary = computed((): DateTimeLibrary => new DateFnsDTL());
    const timeSync = useTimeSync(ntpEndpoint, dateTimeLibrary);

    return { dateTimeLibrary, timeSync };
};
