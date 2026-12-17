<script setup lang="ts">
import { useRoute } from '@/composables/useRoute';
import { useRouteParams } from '@/composables/useRouteParams';
import { pagePropsInject } from '@/injection-keys';
import ConnectedAccountsHeading from '@/Pages/Profile/Partials/ConnectedAccountsHeading.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { safeRoute } from '@/utils/safe-route';
import { faDiscord, faGithub } from '@fortawesome/free-brands-svg-icons';
import { usePage } from '@inertiajs/vue3';
import { computed, inject } from 'vue';

defineProps<{
  githubLinkingEnabled: boolean;
}>();

const route = useRoute();

const pageProps = inject(pagePropsInject);
const routeParams = useRouteParams(route, pageProps);
const page = usePage();

/**
 * Must match the AuthController::ACCOUNT_LINK_ERROR_* constants
 */
const ACCOUNT_LINK_ERRORS = ['expired', 'linkedElsewhere'] as const;
type AccountLinkError = typeof ACCOUNT_LINK_ERRORS[number];

// Flashed by the server when returning from a provider without linking the account, so it is only there for one page load
const accountLinkError = computed<AccountLinkError | null>(() => {
  const flashed = page.flash?.accountLinkError;
  return ACCOUNT_LINK_ERRORS.includes(flashed as AccountLinkError) ? flashed as AccountLinkError : null;
});
</script>

<template>
  <HtCard>
    <template #header>
      <h2>
        {{ $t('profile.accounts.linkAdditional.heading') }}
      </h2>
    </template>
    <p class="mt-1 mb-3">
      {{ $t('profile.accounts.linkAdditional.description') }}
    </p>

    <HtAlert
      v-if="accountLinkError"
      type="error"
      :closable="false"
      class="mb-3"
      data-testid="account-link-error"
    >
      <template #title>
        {{ $t('profile.accounts.linkAdditional.error.heading') }}
      </template>
      <template #text>
        {{ $t(`profile.accounts.linkAdditional.error.${accountLinkError}`) }}
      </template>
    </HtAlert>

    <section class="mb-3">
      <ConnectedAccountsHeading service="discord" />
      <p class="mb-3">
        {{ $t('profile.accounts.linkAdditional.discord.description') }}
      </p>

      <HtLinkButton
        color="primary"
        :icon-start="faDiscord"
        :href="safeRoute('account-links.store', route, {routeParams, additionalParameters: { provider: 'discord' }})"
        method="post"
        as="button"
      >
        {{ $t('profile.accounts.linkAdditional.discord.authorize') }}
      </HtLinkButton>
    </section>

    <section :class="{ 'mb-3': githubLinkingEnabled }">
      <ConnectedAccountsHeading service="crowdin" />
      <p class="mb-3">
        {{ $t('profile.accounts.linkAdditional.crowdin.description') }}
      </p>

      <HtLinkButton
        color="success"
        :href="safeRoute('account-links.store', route, {routeParams, additionalParameters: { provider: 'crowdin' }})"
        method="post"
        as="button"
      >
        {{ $t('profile.accounts.linkAdditional.crowdin.authorize') }}
      </HtLinkButton>
    </section>

    <section
      v-if="githubLinkingEnabled"
      data-testid="github-account-linking"
    >
      <ConnectedAccountsHeading service="github" />
      <p class="mb-3">
        {{ $t('profile.accounts.linkAdditional.github.description') }}
      </p>

      <HtLinkButton
        :icon-start="faGithub"
        :href="safeRoute('account-links.store', route, {routeParams, additionalParameters: { provider: 'github' }})"
        method="post"
        as="button"
      >
        {{ $t('profile.accounts.linkAdditional.github.authorize') }}
      </HtLinkButton>
    </section>
  </HtCard>
</template>
