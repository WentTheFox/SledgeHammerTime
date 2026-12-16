<script setup lang="ts">
import HtOptimizedImage from '@/Reusable/HtOptimizedImage.vue';
import { computed } from 'vue';

const props = defineProps<{
    href: string;
    image: string;
    // Shown instead of `image` when the dark theme is active
    darkImage?: string;
    name?: string;
    desc?: string;
    allowReferrer?: boolean;
    smallSize?: boolean;
    // A page of this site, which opens in the same tab
    isLocal?: boolean;
}>();

const displayName = computed(() => {
    if (props.name) {
        return props.name;
    }

    const url = new URL(props.href);
    return (
        (url.hostname + url.pathname)
            // Remove trailing slashes
            .replace(/\/+$/, '')
            // Add word-break opportunities
            .replace(/([./-]|discord|time|stamp)/g, '$1​')
    );
});
</script>

<template>
    <div :class="['useful-link', { 'small-size': smallSize }]">
        <a
            :href="href"
            :target="isLocal ? undefined : '_blank'"
            :rel="isLocal ? undefined : `noopener${allowReferrer ? '' : ' noreferrer'}`"
            class="link-wrap"
        >
            <div class="link-card">
                <div class="card-top-half">
                    <HtOptimizedImage :src="image" :class="darkImage ? 'theme-light-image' : undefined" alt="" />
                    <HtOptimizedImage v-if="darkImage" :src="darkImage" class="theme-dark-image" alt="" />
                </div>

                <div class="card-bottom-half">
                    <span class="link-name">
                        <slot name="name">{{ displayName }}</slot>
                    </span>

                    <span v-if="desc" class="link-desc">
                        <slot name="desc">{{ desc }}</slot>
                    </span>
                </div>
            </div>
        </a>
    </div>
</template>
