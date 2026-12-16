<script setup lang="ts">
import TimeZonePicker, { TimeZonePickerApi } from '@/Components/home/pickers/TimeZonePicker.vue';
import { useFormControlId } from '@/composables/useFormControlId';
import { dateTimeLibraryInject, positionAnchor } from '@/injection-keys';
import HtInput, { InputApi } from '@/Reusable/HtInput.vue';
import { convertTimeZoneSelectionToString } from '@/utils/time';
import { computed, inject, provide, useTemplateRef } from 'vue';

defineProps<{
    name?: string;
}>();

const model = defineModel<string>({ required: true });

const dtl = inject(dateTimeLibraryInject);
const id = useFormControlId();
const picker = useTemplateRef<TimeZonePickerApi>('timezone-picker');
const inputEl = useTemplateRef<InputApi>('input-el');

const inputValue = computed(() => model.value.replace(/^([+-])/, 'GMT$1'));

const openPopup = (e: KeyboardEvent | MouseEvent) => {
    let viaKeyboard = false;
    if ('key' in e) {
        if (e.key === 'Tab' || e.key === 'Shift') {
            return;
        }
        viaKeyboard = true;
    }

    e.preventDefault();
    const timezone = dtl?.value.getDefaultInitialTimezoneSelection(model.value);
    if (timezone) {
        picker.value?.open(timezone, viaKeyboard ? inputEl.value : null);
    }
};

const positionAnchorName = '--timezone-input';
provide(positionAnchor, positionAnchorName);
</script>

<template>
    <HtInput
        :id="id"
        ref="input-el"
        v-model="inputValue"
        :readonly="true"
        :hide-selection="true"
        :position-anchor-name="positionAnchorName"
        @click.prevent="openPopup"
        @keydown="openPopup"
    />
    <input type="hidden" :name="name" :value="model" />
    <TimeZonePicker
        ref="timezone-picker"
        :save-on-close="false"
        @change="(value) => (model = convertTimeZoneSelectionToString(value))"
    />
</template>
