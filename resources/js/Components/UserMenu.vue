<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import { useRoute } from '@/composables/useRoute';
import { useRouteParams } from '@/composables/useRouteParams';
import { pagePropsInject, userInfoInject, userInfoLoadingInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { PageName } from '@/utils/pages';
import { MISSING_ROUTE_HREF, safeRoute } from '@/utils/safe-route';
import {
  faArrowRightFromBracket,
  faBusinessTime,
  faCaretDown,
  faCaretUp,
  faCompass,
  faUser,
} from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { Link } from '@inertiajs/vue3';
import { computed, inject } from 'vue';
import { Tippy } from 'vue-tippy';

const route = useRoute();
const userInfo = inject(userInfoInject);
const userInfoLoading = inject(userInfoLoadingInject);


const pageProps = inject(pagePropsInject);
const routeParams = useRouteParams(route, pageProps);

const homeRoute = computed(() => safeRoute(PageName.Home, route, {
  routeParams: routeParams.value,
}));
const analyticsRoute = computed(() => safeRoute(PageName.Analytics, route, {
  routeParams: routeParams.value,
}));
const botInfoRoute = computed(() => safeRoute(PageName.BotInfo, route, {
  routeParams: routeParams.value,
}));
const loginRoute = computed(() => safeRoute('login', route, {
  routeParams: routeParams.value,
}));
</script>

<template>
  <div class="user-menu">
    <Tippy
      :interactive="true"
      trigger="click"
      :arrow="false"
    >
      <template #default="{ state, hide, show }">
        <HtButton
          :color="userInfo ? 'primary' : undefined"
          :icon-start="userInfo ? faUser : faCompass"
          :icon-end="state.isVisible ? faCaretDown : faCaretUp"
          :pressed="state.isVisible"
          @click="state.isVisible ? hide : show"
        >
          {{ userInfo ? userInfo.name : $t('global.nav.menu') }}
        </HtButton>
      </template>
      <template #content="{ hide }">
        <nav class="nav">
          <Link
            v-if="homeRoute !== MISSING_ROUTE_HREF"
            :href="homeRoute"
            :class="['nav-link', { current: route().current() === PageName.Home}]"
            @click.passive="hide"
          >
            <PageIcon
              :page="PageName.Home"
              :fixed-width="true"
            />
            <span>{{ $t('actions.home') }}</span>
          </Link>
          <hr class="nav-divider">
          <Link
            :href="botInfoRoute"
            :class="['nav-link', { current: route().current() === PageName.BotInfo}]"
            @click.passive="hide"
          >
            <PageIcon
              :page="PageName.BotInfo"
              :fixed-width="true"
            />
            <span>{{ $t('botInfo.heading') }}</span>
          </Link>
          <Link
            :href="safeRoute(PageName.Api, route, {routeParams})"
            :class="['nav-link', { current: route().current() === PageName.Api}]"
            @click.passive="hide"
          >
            <PageIcon
              :page="PageName.Api"
              :fixed-width="true"
            />
            <span>{{ $t('global.nav.api') }}</span>
          </Link>
          <Link
            v-if="analyticsRoute !== MISSING_ROUTE_HREF"
            :href="analyticsRoute"
            :class="['nav-link', { current: route().current() === PageName.Analytics}]"
            @click.passive="hide"
          >
            <PageIcon
              :page="PageName.Analytics"
              :fixed-width="true"
            />
            <span>{{ $t('global.nav.analytics') }}</span>
          </Link>
          <template v-if="userInfo">
            <hr class="nav-divider">
            <Link
              :href="safeRoute(PageName.Settings, route, {routeParams})"
              :class="['nav-link', { current: route().current() === PageName.Settings}]"
              @click.passive="hide"
            >
              <PageIcon
                :page="PageName.Settings"
                :fixed-width="true"
              />
              <span>{{ $t('global.nav.botSettings') }}</span>
            </Link>
            <Link
              :href="safeRoute(PageName.Profile, route, {routeParams})"
              :class="['nav-link', { current: route().current() === PageName.Profile}]"
              @click.passive="hide"
            >
              <PageIcon
                :page="PageName.Profile"
                :fixed-width="true"
              />
              <span>{{ $t('global.nav.profile') }}</span>
            </Link>
            <HtExternalLink
              v-if="userInfo.horizonAccess"
              :href="safeRoute('horizon.index', route, {routeParams : { view: 'dashboard' }})"
              class="nav-link"
            >
              <FontAwesomeIcon
                :icon="faBusinessTime"
                :fixed-width="true"
              />
              <span>Horizon Dashboard</span>
            </HtExternalLink>
            <Link
              :href="safeRoute('logout', route, {routeParams})"
              method="post"
              as="button"
              class="nav-link"
              @click.passive="hide"
            >
              <FontAwesomeIcon
                :icon="faArrowRightFromBracket"
                :fixed-width="true"
              />
              <span>{{ $t('actions.log_out') }}</span>
            </Link>
          </template>
        </nav>
      </template>
    </Tippy>
    <HtLinkButton
      v-if="!userInfo && loginRoute !== MISSING_ROUTE_HREF"
      color="primary"
      :href="loginRoute"
      :external="true"
      :target-blank="false"
      :loading="userInfoLoading"
    >
      {{ $t('actions.log_in') }}
    </HtLinkButton>
  </div>
</template>
