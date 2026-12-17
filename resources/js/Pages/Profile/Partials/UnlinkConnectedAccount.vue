<script setup lang="ts">
import { useRoute } from '@/composables/useRoute';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtCollapsible from '@/Reusable/HtCollapsible.vue';
import { faLinkSlash, faTimes } from '@fortawesome/free-solid-svg-icons';
import { useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

const props = withDefaults(defineProps<{
  provider: 'discord' | 'crowdin' | 'github';
  accountId: string | number;
  accountName: string;
  routeName: string;
  routeParams: Record<string, string | number>;
  /**
   * The account cannot be unlinked right now (it is the only Discord account the user logs in with):
   * the button still shows, disabled, with an alert underneath explaining why
   */
  disabled?: boolean;
}>(), {
  disabled: false,
});

const route = useRoute();
const form = useForm({});
const confirming = ref(false);

// preserveState off, like deleting a credit override: the profile page caches the Crowdin accounts locally, and
// keeping that state would leave the just-unlinked account (and its overrides section) on screen until a reload
const unlink = () => {
  form.delete(route(props.routeName, props.routeParams), {
    preserveScroll: true,
    preserveState: false,
    onSuccess: () => {
      confirming.value = false;
    },
  });
};
</script>

<template>
  <div :data-testid="`unlink-${provider}-account-${accountId}`">
    <HtButton
      color="danger"
      :icon-start="faLinkSlash"
      :pressed="confirming"
      :disabled="disabled || confirming"
      @click="confirming = true"
    >
      {{ $t('profile.accounts.unlink.button') }}
    </HtButton>
  </div>
  <HtCollapsible
    class="account-list-item-details"
    :visible="confirming"
  >
    <p class="mb-3">
      {{ $t(`profile.accounts.unlink.${provider}.confirm`, { name: accountName }) }}
    </p>

    <div>
      <HtButton
        class="me-3"
        :icon-start="faTimes"
        @click="confirming = false"
      >
        {{ $t('actions.cancel') }}
      </HtButton>

      <HtButton
        color="danger"
        :disabled="form.processing"
        :aria-busy="form.processing ? 'true' : undefined"
        :icon-start="faLinkSlash"
        @click="unlink"
      >
        {{ $t('profile.accounts.unlink.button') }}
      </HtButton>
    </div>
  </HtCollapsible>
  <HtAlert
    v-if="disabled"
    type="info"
    :closable="false"
    class="account-list-item-details"
  >
    <template #text>
      {{ $t('profile.accounts.unlink.discord.onlyAccount') }}
    </template>
  </HtAlert>
</template>
