<script setup lang="ts">
import { useRoute } from '@/composables/useRoute';
import { useRouteParams } from '@/composables/useRouteParams';
import { localSettingsInject, pagePropsInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtHeader from '@/Reusable/HtHeader.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { pageIcons, PageName } from '@/utils/pages';
import { MISSING_ROUTE_HREF, safeRoute } from '@/utils/safe-route';
import { faBars } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { computed, inject } from 'vue';

const localSettingsValue = inject(localSettingsInject);
const isOpen = computed(() => Boolean(localSettingsValue?.sidebarOpen));
const isOnRight = computed(() => Boolean(localSettingsValue?.rawSidebarOnRight));

const route = useRoute();
const pageProps = inject(pagePropsInject);
const routeParams = useRouteParams(route, pageProps);
// Built from the route parameters, so the picked timestamp and timezone (`t` and `tz`) carry over back to the picker
const homeRoute = computed(() => safeRoute(PageName.Home, route, {
  routeParams: routeParams.value,
}));
const isHome = computed(() => {
  const current = route().current();
  return current === PageName.Home || current === 'root';
});
</script>

<template>
  <HtHeader :swap-slots="isOnRight">
    <template #left>
      <HtButton
        v-if="localSettingsValue"
        color="primary"
        :disabled="isOpen"
        @click="localSettingsValue.setSidebarOpen(true)"
      >
        <FontAwesomeIcon :icon="faBars" />
      </HtButton>
    </template>
    <template #right>
      <HtLinkButton
        v-if="!isHome && homeRoute !== MISSING_ROUTE_HREF"
        :href="homeRoute"
        :icon-start="pageIcons[PageName.Home]"
        class="header-home-button"
        :title="$t('actions.home')"
      >
        {{ $t('actions.home') }}
      </HtLinkButton>
    </template>
  </HtHeader>
</template>
