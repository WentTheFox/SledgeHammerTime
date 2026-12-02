<script setup lang="ts">
import { useLayout } from '@/composables/useLayout';
import { defaultLayoutProps, LayoutProps } from '@/injection-keys';

const props = withDefaults(defineProps<Partial<LayoutProps>>(), defaultLayoutProps);

useLayout(props);
</script>

<template>
    <main class="mx-auto flex min-h-screen max-w-4xl flex-col gap-4 p-4">
        <slot />
    </main>
</template>
