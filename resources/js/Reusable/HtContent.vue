<script setup lang="ts">
import HtSidebar from '@/Reusable/HtSidebar.vue';
import { useSlots } from 'vue';

const slots = useSlots();
</script>

<template>
    <HtSidebar>
        <template v-if="slots.sidebarWidgets" #widgets>
            <slot name="sidebarWidgets" />
        </template>
        <div class="content-container">
            <main class="content">
                <slot />
            </main>
        </div>
    </HtSidebar>
</template>
