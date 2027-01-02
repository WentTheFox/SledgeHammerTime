<script setup lang="ts">
import type { InputSelectorImplProps } from '@/Components/home/inputs/InputSelector.vue';
import { useFormControlDisabled } from '@/composables/useFormControlDisabled';
import { useFormControlId } from '@/composables/useFormControlId';
import { timestampInject } from '@/injection-keys';
import HtInput from '@/Reusable/HtInput.vue';
import { inject, ref, watch } from 'vue';

const props = defineProps<InputSelectorImplProps>();

const ts = inject(timestampInject);
const id = useFormControlId();
const effectiveDisabled = useFormControlDisabled(props);

const selectedTime = ref('');

const changeTime = () => {
    ts?.changeTimeString(selectedTime.value);
};

watch(
    ts!.currentTime,
    (currentTime) => {
        if (!currentTime) {
            selectedTime.value = '';
            return;
        }

        selectedTime.value = currentTime;
    },
    { immediate: true },
);
</script>

<template>
    <div>
        <HtInput
            :id="id"
            v-model="selectedTime"
            type="time"
            step="1"
            :disabled="effectiveDisabled"
            @change="changeTime"
        />
    </div>
</template>
