<script setup lang="ts">
import PickerContent from '@/Components/home/PickerContent.vue';
import InputSettings from '@/Components/sidebar/InputSettings.vue';
import TimeSync from '@/Components/sidebar/TimeSync.vue';
import Layout from '@/Layouts/DefaultLayout.vue';
import { Head } from '@inertiajs/vue3';

defineProps<{
    initialUtcDate?: string;
    initialUtcTime?: string;
    initialTimestamp?: number;
}>();
</script>

<template>
    <Head title="" />

    <Layout>
        <template #sidebarWidgets>
            <InputSettings />
            <TimeSync />
        </template>
        <PickerContent
            :initial-date="initialUtcDate"
            :initial-time="initialUtcTime"
            :initial-timestamp="initialTimestamp"
        />
    </Layout>
</template>
