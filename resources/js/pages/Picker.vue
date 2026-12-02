<script setup lang="ts">
import PickerContent from '@/Components/home/PickerContent.vue';
import PickerLayout from '@/Layouts/PickerLayout.vue';

defineProps<{
    initialUtcDate?: string;
    initialUtcTime?: string;
    initialTimestamp?: number;
}>();
</script>

<template>
    <PickerLayout>
        <PickerContent
            :initial-date="initialUtcDate"
            :initial-time="initialUtcTime"
            :initial-timestamp="initialTimestamp"
        />
    </PickerLayout>
</template>
