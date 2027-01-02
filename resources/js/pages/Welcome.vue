<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

defineProps<{
    laravelVersion: string;
}>();

const docs = 'https://laravel.com/rust/docs';

// Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU.
const canvas = ref<HTMLCanvasElement | null>(null);
const rendering = ref(false);
let stop: (() => void) | undefined;
let cancelled = false;

onMounted(() => {
    import('../welcome/terrain')
        .then(({ renderTerrain }) => renderTerrain(canvas.value!))
        .then((dispose) => {
            if (cancelled) return dispose();
            stop = dispose;
            rendering.value = true;
        })
        .catch(() => undefined);
});

onBeforeUnmount(() => {
    cancelled = true;
    stop?.();
});
</script>

<template>
    <div
        class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]"
    >
        <div
            v-if="!rendering"
            class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
            :style="{ backgroundImage: `url(${sky})` }"
        />
        <canvas ref="canvas" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full" />

        <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
            <img
                :src="laravel"
                alt="Laravel"
                :title="`Laravel for Rust v${laravelVersion}`"
                class="h-6 w-auto opacity-65"
            />
            <a
                :href="docs"
                target="_blank"
                class="font-medium text-zinc-450 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500 text-[11px]"
            >
                Documentation
            </a>
        </footer>
    </div>
</template>
