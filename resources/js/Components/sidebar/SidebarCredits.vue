<script setup lang="ts">
import ContributorCredits from '@/Components/sidebar/ContributorCredits.vue';
import DeveloperCredit from '@/Components/sidebar/DeveloperCredit.vue';
import TranslationCredits from '@/Components/sidebar/TranslationCredits.vue';
import { useCrowdinData } from '@/composables/useCrowdinData';
import { useLocale } from '@/composables/useLocale';
import { useRoute } from '@/composables/useRoute';
import { useRouteParams } from '@/composables/useRouteParams';
import { useUiLocale } from '@/composables/useUiLocale';
import { pagePropsInject } from '@/injection-keys';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import HtTranslate from '@/Reusable/HtTranslate.vue';
import { GITHUB_REPO_URL } from '@/utils/app';
import { safeRoute } from '@/utils/safe-route';
import { faGithub, faOsi } from '@fortawesome/free-brands-svg-icons';
import {
  faBan,
  faCode,
  faCodeBranch,
  faFileContract,
  faHeartPulse,
  faInfo,
  faLanguage,
  faUser,
} from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { Link } from '@inertiajs/vue3';
import { computed, inject } from 'vue';

const route = useRoute();
const pageProps = inject(pagePropsInject);
const routeParams = useRouteParams(route, pageProps);
const statusPageUrl = computed(() => pageProps?.value.app?.statusPageUrl ?? null);
const locale = useLocale(pageProps);
const uiLocale = useUiLocale(pageProps, locale);

const crowdinData = useCrowdinData();

const translationCredits = computed(() => {
  const credits = crowdinData?.value?.credits;
  if (!credits || credits.length === 0) return null;
  return [...credits].sort((cr1, cr2) => cr1.displayName.localeCompare(cr2.displayName, uiLocale.value));
});
</script>

<template>
  <section class="credits-section">
    <header>
      <FontAwesomeIcon
        :icon="faInfo"
        :fixed-width="true"
      />
      <span class="ms-1">{{ $t('global.sidebar.credits.title') }}</span>
    </header>
    <div class="credits-block">
      <div class="credits-block-icon">
        <FontAwesomeIcon
          :icon="faUser"
          :fixed-width="true"
        />
      </div>
      <div class="credits-block-content">
        <HtTranslate i18n-key="global.sidebar.credits.developedBy">
          <template #1>
            <DeveloperCredit />
          </template>
        </HtTranslate>
      </div>
    </div>
    <div
      v-if="pageProps?.contributors?.length"
      class="credits-block"
      data-testid="contributor-credits"
    >
      <div class="credits-block-icon">
        <FontAwesomeIcon
          :icon="faCodeBranch"
          :fixed-width="true"
        />
      </div>
      <div class="credits-block-content">
        <HtTranslate i18n-key="global.sidebar.credits.contributionsBy">
          <template #1>
            <ContributorCredits :contributors="pageProps.contributors" />
          </template>
        </HtTranslate>
      </div>
    </div>
    <div class="credits-block">
      <div class="credits-block-icon">
        <FontAwesomeIcon
          :icon="faCode"
          :fixed-width="true"
        />
      </div>
      <div class="credits-block-content">
        <HtTranslate i18n-key="global.sidebar.credits.using">
          <template #1>
            <ul class="external-libraries-credit">
              <li>
                <HtExternalLink href="https://fontawesome.com/license/free">
                  {{ $t('global.sidebar.credits.fontAwesomeFree') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://laravel.com/">
                  {{ $t('global.sidebar.credits.laravel') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://vuejs.org/">
                  {{ $t('global.sidebar.credits.vueJs') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://date-fns.org/">
                  {{ $t('global.sidebar.credits.dateFns') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://vue-tippy.netlify.app/">
                  {{ $t('global.sidebar.credits.vueTippy') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://github.com/wanasit/chrono">
                  {{ $t('global.sidebar.credits.chrono') }}
                </HtExternalLink>
              </li>
              <li>
                <HtExternalLink href="https://wentthefox.github.io/HammerTimeCSS/">
                  {{ $t('global.sidebar.credits.hammerTimeCss') }}
                </HtExternalLink>
              </li>
            </ul>
          </template>
        </HtTranslate>
      </div>
    </div>
    <div
      v-if="translationCredits && translationCredits.length > 0"
      class="credits-block"
    >
      <div class="credits-block-icon">
        <FontAwesomeIcon
          :icon="faLanguage"
          :fixed-width="true"
        />
      </div>
      <div class="credits-block-content">
        <HtTranslate i18n-key="global.sidebar.credits.translatedBy">
          <template #1>
            <TranslationCredits :credits="translationCredits" />
          </template>
        </HtTranslate>
      </div>
    </div>
    <p class="open-source mb-3">
      <FontAwesomeIcon
        :icon="faOsi"
        class="me-1"
      />
      {{ $t('global.sidebar.credits.openSourceSoftware') }}
    </p>
    <p class="view-source mb-3">
      <HtExternalLink :href="GITHUB_REPO_URL">
        <FontAwesomeIcon
          :icon="faGithub"
          class="me-1"
        />
        {{ $t('global.sidebar.credits.viewSourceCode') }}
      </HtExternalLink>
    </p>
    <p class="not-affiliated mb-3">
      <FontAwesomeIcon
        :icon="faBan"
        class="me-1"
      />
      {{ $t('global.sidebar.credits.notAffiliated') }}
    </p>
    <p
      v-if="statusPageUrl"
      class="mb-3"
    >
      <HtExternalLink :href="statusPageUrl">
        <FontAwesomeIcon
          :icon="faHeartPulse"
          class="me-1"
        />
        {{ $t('global.sidebar.credits.status') }}
      </HtExternalLink>
    </p>
    <p>
      <Link :href="safeRoute('legal', route, {routeParams})">
        <FontAwesomeIcon
          :icon="faFileContract"
          class="me-1"
        />
        {{ $t('global.nav.legal') }}
      </Link>
    </p>
  </section>
</template>
