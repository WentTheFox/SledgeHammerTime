<script setup lang="ts">
import { faDiscord, faGithub } from '@fortawesome/free-brands-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';

defineProps<{
    service: 'discord' | 'crowdin' | 'github';
}>();
</script>

<template>
    <h3 class="mb-2">
        <FontAwesomeIcon v-if="service === 'discord'" :icon="faDiscord" class="me-1" />
        <FontAwesomeIcon v-else-if="service === 'github'" :icon="faGithub" class="me-1" />
        {{ $t(`profile.accounts.${service}`) }}
    </h3>
</template>
