<script setup lang="ts">
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { dateTimeLibraryInject } from '@/injection-keys';
import { isValidMessageTimestampFormat } from '@/model/message-timestamp-format';
import type { ComboboxAddonComponentProps } from '@/utils/combobox';
import { computed, inject } from 'vue';

const props = defineProps<ComboboxAddonComponentProps>();

const dtl = inject(dateTimeLibraryInject);

const format = computed(() => (isValidMessageTimestampFormat(props.option.value) ? props.option.value : null));
</script>

<template>
    <TimestampPreview v-if="format && dtl" :ts="dtl.now()" :format="format" />
</template>
