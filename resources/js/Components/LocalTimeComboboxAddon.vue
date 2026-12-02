<script setup lang="ts">
import { useDateLibraryLocale } from '@/composables/useDateLibraryLocale';
import { dateTimeLibraryInject, localSettingsInject } from '@/injection-keys';
import { MessageTimestampFormat } from '@/model/message-timestamp-format';
import { ComboboxOption } from '@/utils/combobox';
import { inject, onMounted, onUnmounted, ref, watch } from 'vue';

const props = defineProps<{
    option: ComboboxOption;
}>();

const localTime = ref<string>('');
const localTimeCalculatorInterval = ref<null | ReturnType<typeof setInterval>>(null);
const dtl = inject(dateTimeLibraryInject);
const dateLibLocale = useDateLibraryLocale(dtl);
const settings = inject(localSettingsInject);

const updateLocalTime = () => {
    if (!dtl || !dateLibLocale.value) {
        localTime.value = '';
        return;
    }
    const zonedNowValue = dtl.value.nowInZone(props.option.value).setLocale(dateLibLocale.value);
    localTime.value = zonedNowValue.formatDiscordTimestamp(MessageTimestampFormat.SHORT_TIME, settings?.hourCycle);
};

onMounted(() => {
    updateLocalTime();
    localTimeCalculatorInterval.value = setInterval(updateLocalTime, 1e3);
});
onUnmounted(() => {
    if (localTimeCalculatorInterval.value !== null) {
        clearInterval(localTimeCalculatorInterval.value);
    }
});

watch([dtl, dateLibLocale], () => {
    updateLocalTime();
});
</script>

<template>
    <span class="local-time">{{ localTime }}</span>
</template>
