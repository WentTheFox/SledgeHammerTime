<script setup lang="ts">
import type { InputSelectorImplProps } from '@/Components/home/inputs/InputSelector.vue';
import DateTimePicker, { DateTimePickerApi } from '@/Components/home/pickers/DateTimePicker.vue';
import { useDateLibraryLocale } from '@/composables/useDateLibraryLocale';
import { useFormControlDisabled } from '@/composables/useFormControlDisabled';
import { useFormControlId } from '@/composables/useFormControlId';
import { dateTimeLibraryInject, localSettingsInject, positionAnchor, timestampInject } from '@/injection-keys';
import HtInput, { InputApi } from '@/Reusable/HtInput.vue';
import { keyboardOrMouseEventHandlerFactory } from '@/utils/events';
import { computed, inject, provide, useTemplateRef } from 'vue';

const props = defineProps<InputSelectorImplProps>();

const ts = inject(timestampInject);
const id = useFormControlId();
const effectiveDisabled = useFormControlDisabled(props);
const dtl = inject(dateTimeLibraryInject);
const settings = inject(localSettingsInject);

const dateLibLocale = useDateLibraryLocale(dtl);
const selectedDateTime = computed(() => {
    if (dtl?.value && dateLibLocale.value) {
        const currentDateValue = ts?.currentDate.value;
        if (currentDateValue) {
            const currentTimeValue = ts?.currentTime.value;
            if (currentTimeValue) {
                return dtl.value.convertIsoToLocalizedDateTimeInputValue(
                    currentDateValue,
                    currentTimeValue,
                    dateLibLocale.value,
                    settings?.hourCycle,
                );
            }
        }
    }

    return '';
});
const datetimepicker = useTemplateRef<DateTimePickerApi>('date-time-picker');
const inputEl = useTemplateRef<InputApi>('input-el');

const openPopup = keyboardOrMouseEventHandlerFactory((_: KeyboardEvent | MouseEvent, viaKeyboard: boolean) => {
    if (!ts) return;

    const currentTs = ts.currentTimestamp.value;
    if (!currentTs) {
        console.error('Could not get current timestamp with timezone');
        return;
    }
    datetimepicker.value?.open(currentTs, viaKeyboard ? inputEl.value?.inputEl : null);
    window.requestAnimationFrame(() => {
        datetimepicker.value?.changeFocus('year', true);
    });
});

const changeDateTime = (value: string) => {
    ts?.changeDateTimeString(value);
};

const positionAnchorName = '--date-time-input';
provide(positionAnchor, positionAnchorName);
</script>

<template>
    <div>
        <HtInput
            :id="id"
            ref="input-el"
            :model-value="selectedDateTime"
            :readonly="true"
            :disabled="effectiveDisabled"
            :hide-selection="true"
            :position-anchor-name="positionAnchorName"
            @click.prevent="openPopup"
            @keydown="openPopup"
        />
        <DateTimePicker ref="date-time-picker" @selected="changeDateTime" />
    </div>
</template>
