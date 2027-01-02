<script setup lang="ts">
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { faRightLeft } from '@fortawesome/free-solid-svg-icons';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

const page = usePage();
// Both sites have the same routes, so the visitor stays on the page they were looking at
const otherSiteUrl = computed(() => 'https://hammertime.cyou' + page.url);
</script>

<template>
  <HtLinkButton
    class="site-switch full-width justify-center"
    color="warning"
    :href="otherSiteUrl"
    :external="true"
    :target-blank="false"
    :icon-start="faRightLeft"
  >
    {{ $t('global.siteSwitch.toNew') }}
  </HtLinkButton>
</template>
