<script setup lang="ts">
import { faDiscord, faGithub } from '@fortawesome/free-brands-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { computed } from 'vue';

const props = defineProps<{
  service: 'discord' | 'crowdin' | 'github';
}>();

const serviceIcon = computed(() => ({ discord: faDiscord, crowdin: null, github: faGithub })[props.service]);
</script>

<template>
  <h3 class="mb-2">
    <FontAwesomeIcon
      v-if="serviceIcon"
      :icon="serviceIcon"
      class="me-1"
    />
    {{ $t(`profile.accounts.${service}`) }}
  </h3>
</template>
