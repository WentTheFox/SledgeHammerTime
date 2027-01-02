<script setup lang="ts">
import type { InputSelectorImplProps } from '@/Components/home/inputs/InputSelector.vue';
import TimePicker, { TimePickerPopupApi } from '@/Components/home/pickers/TimePicker.vue';
import { useDateLibraryLocale } from '@/composables/useDateLibraryLocale';
import { useFormControlDisabled } from '@/composables/useFormControlDisabled';
import { useFormControlId } from '@/composables/useFormControlId';
import { dateTimeLibraryInject, localSettingsInject, positionAnchor, timestampInject } from '@/injection-keys';
import HtInput, { InputApi } from '@/Reusable/HtInput.vue';
import { DialMode } from '@/utils/dial';
import { keyboardOrMouseEventHandlerFactory } from '@/utils/events';
import { computed, inject, provide, useTemplateRef } from 'vue';

const props = defineProps<InputSelectorImplProps>();

const ts = inject(timestampInject);
const id = useFormControlId();
const effectiveDisabled = useFormControlDisabled(props);
const dtl = inject(dateTimeLibraryInject);
const settings = inject(localSettingsInject);

const dateLibLocale = useDateLibraryLocale(dtl);
const selectedTime = computed(() => {
    if (dtl?.value && dateLibLocale.value) {
        const currentTimeValue = ts?.currentTime.value;
        if (currentTimeValue) {
            return dtl.value.convertIsoToLocalizedTimeInputValue(
                currentTimeValue,
                dateLibLocale.value,
                settings?.hourCycle,
            );
        }
    }

    return '';
});
const timepicker = useTemplateRef<TimePickerPopupApi>('time-picker');
const inputEl = useTemplateRef<InputApi>('input-el');

const openPopup = keyboardOrMouseEventHandlerFactory((_: KeyboardEvent | MouseEvent, viaKeyboard) => {
    if (!ts) return;

    const currentTsWithTimezone = ts.currentTimestamp.value?.replaceZone(ts.currentTimezone.value);
    if (!currentTsWithTimezone) {
        console.error('Could not get current timestamp with timezone');
        return;
    }
    timepicker.value?.open(currentTsWithTimezone, viaKeyboard ? inputEl.value?.inputEl : null);
    window.requestAnimationFrame(() => {
        timepicker.value?.changeFocus(DialMode.Hours, true);
    });
});

const changeTime = (value: string) => {
    ts?.changeTimeString(value);
};

const positionAnchorName = '--time-input';
provide(positionAnchor, positionAnchorName);
</script>

<template>
    <div>
        <HtInput
            :id="id"
            ref="input-el"
            :model-value="selectedTime"
            :readonly="true"
            :disabled="effectiveDisabled"
            :hide-selection="true"
            :position-anchor-name="positionAnchorName"
            @click.prevent="openPopup"
            @keydown="openPopup"
        />
        <TimePicker ref="time-picker" @selected="changeTime" />
    </div>
</template>
