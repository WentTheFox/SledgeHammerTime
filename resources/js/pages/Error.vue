<script setup lang="ts">
import NotFound from '@/Components/errors/NotFound.vue';

defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <NotFound v-if="error.status === 404" />
    <div v-else class="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
        <main class="flex items-center gap-4 text-[#706f6c]">
            <span class="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
                {{ error.status }}
            </span>
            <p class="text-sm">{{ error.message }}</p>
        </main>
    </div>
</template>
