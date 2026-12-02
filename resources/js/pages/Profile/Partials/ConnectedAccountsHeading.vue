<script setup lang="ts">
import { faDiscord } from '@fortawesome/free-brands-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';

defineProps<{
    service: 'discord' | 'crowdin';
}>();
</script>

<template>
    <h3 class="mb-2">
        <FontAwesomeIcon v-if="service === 'discord'" :icon="faDiscord" class="me-1" />
        {{ $t(`profile.accounts.${service}`) }}
    </h3>
</template>
