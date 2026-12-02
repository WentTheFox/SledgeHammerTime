<script setup lang="ts">
import ApplicationLogo from '@/Components/ApplicationLogo.vue';
import { Link, usePage } from '@inertiajs/vue3';

withDefaults(
    defineProps<{
        swapSlots?: boolean;
    }>(),
    {
        swapSlots: false,
    },
);

const page = usePage();
</script>

<template>
    <div class="header">
        <div class="header-left">
            <slot v-if="swapSlots" name="right" />
            <slot v-else name="left" />
        </div>
        <Link :href="page.props.homeUrl ?? '/'" class="header-brand">
            <ApplicationLogo :size="10" />
            <span class="header-brand-text">
                {{ page.props.name }}
            </span>
        </Link>
        <div class="header-right">
            <slot v-if="swapSlots" name="left" />
            <slot v-else name="right" />
        </div>
    </div>
</template>
