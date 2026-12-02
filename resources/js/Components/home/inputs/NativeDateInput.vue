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

const selectedDate = ref('');

const changeDate = () => {
    ts?.changeDateString(selectedDate.value);
};

watch(
    ts!.currentDate,
    (currentDate) => {
        if (!currentDate) {
            selectedDate.value = '';
            return;
        }

        selectedDate.value = currentDate;
    },
    { immediate: true },
);
</script>

<template>
    <div>
        <HtInput :id="id" v-model="selectedDate" type="date" :disabled="effectiveDisabled" @change="changeDate" />
    </div>
</template>
