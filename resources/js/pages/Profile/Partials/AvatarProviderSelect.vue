<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import { avatarUrlMapInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import HtFormCombobox from '@/Reusable/HtFormCombobox.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormRadio from '@/Reusable/HtFormRadio.vue';
import HtInput from '@/Reusable/HtInput.vue';
import { AVATAR_PROVIDERS, avatarEmailToHash, type AvatarProviderName } from '@/utils/avatarUri';
import type { ComboboxOption } from '@/utils/combobox';
import { faCircleUser } from '@fortawesome/free-regular-svg-icons';
import { faAt, faRotateLeft, faUser } from '@fortawesome/free-solid-svg-icons';
import { computed, provide, ref, watch } from 'vue';
import AvatarProviderAddon from './AvatarProviderAddon.vue';

const providerModel = defineModel<string | null>('provider', { default: null });
const idModel = defineModel<string | null>('id', { default: null });

const props = defineProps<{
    translatorId: string;
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
    defaultCrowdinId?: string;
    /** Adds a first option that overrides nothing */
    defaultLabel?: string;
    disabled?: boolean;
    errors: Record<string, string | undefined>;
}>();

const selectedProvider = ref<AvatarProviderName | null>(null);
const selectedAccountId = ref<string | null>(null);
// Set from the stored URI, or computed from the email the person types
const avatarHash = ref<string | undefined>(undefined);
const avatarEmail = ref('');

function initFromParts(provider: string | null, id: string | null) {
    if (provider === 'gravatar' || provider === 'libravatar') {
        selectedProvider.value = provider;
        avatarHash.value = id ?? undefined;
        selectedAccountId.value = null;
    } else {
        selectedProvider.value =
            AVATAR_PROVIDERS.find((v) => v === provider) ?? (props.defaultCrowdinId ? 'crowdin' : null);
        selectedAccountId.value = id ?? props.defaultCrowdinId ?? null;
        avatarHash.value = undefined;
    }
    avatarEmail.value = '';
}

initFromParts(providerModel.value, idModel.value);

const computedId = computed((): string | null => {
    if (!selectedProvider.value) return null;
    if (selectedProvider.value === 'gravatar' || selectedProvider.value === 'libravatar') {
        return avatarHash.value ?? null;
    }
    return selectedAccountId.value;
});

watch([selectedProvider, computedId], ([provider, id]) => {
    providerModel.value = provider;
    idModel.value = id;
});

// The parent resets the values, for example after a proposal was cancelled
watch([providerModel, idModel], ([newProvider, newId]) => {
    if (newProvider !== selectedProvider.value || newId !== computedId.value) {
        initFromParts(newProvider, newId);
    }
});

watch(avatarEmail, (email) => {
    const trimmed = email.trim();
    if (trimmed) {
        avatarHash.value = avatarEmailToHash(trimmed);
    }
});

function onProviderChange(provider: AvatarProviderName) {
    if (selectedProvider.value !== provider) {
        selectedProvider.value = provider;
        selectedAccountId.value = null;
    }
}

const isDefaultCrowdinAvatar = computed(
    () =>
        props.defaultCrowdinId !== undefined &&
        selectedProvider.value === 'crowdin' &&
        selectedAccountId.value === props.defaultCrowdinId,
);

function resetToDefaultCrowdin() {
    selectedProvider.value = 'crowdin';
    selectedAccountId.value = props.defaultCrowdinId ?? null;
}

const discordOptions = computed((): ComboboxOption[] =>
    props.discordUsers.map((user) => ({ label: user.name, value: user.id, description: user.id })),
);

const crowdinOptions = computed((): ComboboxOption[] =>
    props.crowdinUsers.map((user) => ({
        label: user.fullName ?? user.username,
        value: String(user.id),
        description: String(user.id),
    })),
);

const activeOptions = computed((): ComboboxOption[] => {
    if (selectedProvider.value === 'discord') return discordOptions.value;
    if (selectedProvider.value === 'crowdin') return crowdinOptions.value;
    return [];
});

const providedAvatarUrlMap = computed((): Record<string, string> => {
    if (selectedProvider.value === 'discord') {
        return Object.fromEntries(props.discordUsers.map((user) => [user.id, user.avatarUrl]));
    }
    if (selectedProvider.value === 'crowdin') {
        return Object.fromEntries(
            props.crowdinUsers
                .filter((user) => user.avatarUrl)
                .map((user) => [String(user.id), user.avatarUrl as string]),
        );
    }
    return {};
});

provide(avatarUrlMapInject, providedAvatarUrlMap);
</script>

<template>
    <HtFormControl
        :id="`avatar-provider-${translatorId}`"
        :label="$t('profile.creditOverrides.avatarProvider')"
        :label-icon="faCircleUser"
    >
        <HtFormRadio
            v-if="defaultLabel"
            :id="`avatar-provider-${translatorId}-default`"
            :name="`avatar-provider-${translatorId}`"
            value=""
            :label="defaultLabel"
            :checked="selectedProvider === null"
            :disabled="disabled"
            @change="selectedProvider = null"
        />
        <HtFormRadio
            v-for="provider in AVATAR_PROVIDERS"
            :id="`avatar-provider-${translatorId}-${provider}`"
            :key="provider"
            :name="`avatar-provider-${translatorId}`"
            :value="provider"
            :label="$t(`profile.creditOverrides.avatarProviders.${provider}`)"
            :checked="selectedProvider === provider"
            :disabled="disabled"
            @change="onProviderChange(provider)"
        />
    </HtFormControl>

    <HtFormControl
        v-if="selectedProvider === 'gravatar' || selectedProvider === 'libravatar'"
        :id="`avatar-email-${translatorId}`"
        :label="$t('profile.creditOverrides.gravatarEmail')"
        :label-icon="faAt"
        :full-width="true"
    >
        <HtInput
            v-model="avatarEmail"
            type="text"
            inputmode="email"
            class="mt-1"
            :placeholder="avatarHash"
            :disabled="disabled"
            :full-width="true"
        />
        <template #message>
            <FormMessage type="description">
                <template #message>
                    {{
                        $t(
                            selectedProvider === 'gravatar'
                                ? 'profile.creditOverrides.gravatarDescription'
                                : 'profile.creditOverrides.libravatarDescription',
                        ).replace(/<\/?t1>/g, '')
                    }}
                    <HtExternalLink
                        :href="selectedProvider === 'gravatar' ? 'https://gravatar.com/' : 'https://libravatar.org/'"
                    >
                        {{ $t(`profile.creditOverrides.avatarProviders.${selectedProvider}`) }}
                    </HtExternalLink>
                </template>
            </FormMessage>
            <FormMessage type="error" class="mt-2" :message="errors.avatar_id" />
        </template>
    </HtFormControl>

    <HtFormControl
        v-else-if="selectedProvider === 'discord' || selectedProvider === 'crowdin'"
        :id="`avatar-account-${translatorId}`"
        :label="$t('profile.creditOverrides.avatarAccount')"
        :label-icon="faUser"
        :has-combobox="true"
    >
        <HtFormCombobox
            v-model="selectedAccountId"
            :options="activeOptions"
            :addon-component="AvatarProviderAddon"
            addon-mode="static"
            :allow-typing="false"
            :disabled="disabled"
        />
        <template #message>
            <FormMessage type="error" class="mt-2" :message="errors.avatar_id" />
        </template>
    </HtFormControl>

    <HtButton
        v-if="defaultCrowdinId !== undefined"
        type="button"
        class="mt-1"
        :icon-start="faRotateLeft"
        :disabled="disabled || isDefaultCrowdinAvatar"
        @click="resetToDefaultCrowdin"
    >
        {{ $t('actions.restore') }}
    </HtButton>
</template>
