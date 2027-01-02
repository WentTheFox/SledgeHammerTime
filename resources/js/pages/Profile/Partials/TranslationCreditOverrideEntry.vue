<script setup lang="ts">
import type { CrowdinUserInfoProps, Translator } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtBadge from '@/Reusable/HtBadge.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtCardFormsSection from '@/Reusable/HtCardFormsSection.vue';
import HtCollapsible from '@/Reusable/HtCollapsible.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormRadio from '@/Reusable/HtFormRadio.vue';
import { LANGUAGES, type AvailableLanguage } from '@/utils/language-settings';
import { route } from '@/utils/route';
import { faTimes, faTrash } from '@fortawesome/free-solid-svg-icons';
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import TranslationCreditOverrideEntryCopyForm from './TranslationCreditOverrideEntryCopyForm.vue';
import TranslationCreditOverrideEntryEditForm from './TranslationCreditOverrideEntryEditForm.vue';

const props = defineProps<{
    translator: Translator;
    allTranslators: Translator[];
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
}>();

const languageName = computed(
    () => LANGUAGES[props.translator.languageCode as AvailableLanguage]?.nativeName ?? props.translator.languageCode,
);

const ownerCrowdinUser = computed(() =>
    props.crowdinUsers.find((user) => user.translators?.some((translator) => translator.id === props.translator.id)),
);
const ownerCrowdinUserId = computed(() => (ownerCrowdinUser.value ? String(ownerCrowdinUser.value.id) : null));

const deleteForm = useForm({});
const confirmingDelete = ref(false);

const isRejected = computed(() => props.translator.proposal?.rejectedAt != null);
const pendingReview = computed(() => props.translator.proposal !== null && !isRejected.value);

const approvedAvatarAccountName = computed(() => {
    const override = props.translator.override;
    if (!override?.avatarId) return null;
    if (override.avatarProvider === 'crowdin') {
        const user = props.crowdinUsers.find((candidate) => String(candidate.id) === override.avatarId);
        return user ? (user.fullName ?? user.username) : null;
    }
    if (override.avatarProvider === 'discord') {
        return props.discordUsers.find((candidate) => candidate.id === override.avatarId)?.name ?? null;
    }
    return null;
});

const deleteOverride = () => {
    deleteForm.delete(
        route('credit_overrides.destroy', {
            crowdin_user: ownerCrowdinUserId.value ?? '',
            language_code: props.translator.languageCode,
        }),
        {
            preserveScroll: true,
            preserveState: false,
            onSuccess: () => {
                confirmingDelete.value = false;
            },
        },
    );
};

const selectedUpdateMethod = ref<'copy' | 'edit'>('edit');
</script>

<template>
    <HtCardFormsSection>
        <template #header>
            {{ languageName }} ({{ translator.languageCode }})
            <HtBadge
                v-if="translator.override || translator.proposal"
                class="credit-override-status ms-2"
                :color="isRejected ? 'red' : pendingReview ? 'yellow' : 'green'"
            >
                <template #prefix>
                    {{ $t('profile.creditOverrides.statusPrefix') }}
                </template>
                {{
                    isRejected
                        ? $t('profile.creditOverrides.status.rejected')
                        : pendingReview
                          ? $t('profile.creditOverrides.status.inReview')
                          : $t('profile.creditOverrides.status.approved')
                }}
            </HtBadge>
        </template>

        <HtAlert
            v-if="translator.override !== null"
            type="info"
            class="credit-override-approved-values"
            :closable="false"
        >
            <template #title>
                {{ $t('profile.creditOverrides.currentlyApproved') }}
            </template>
            <template #text>
                <p v-if="translator.override.displayName">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.displayName') }}:</strong>
                    {{ translator.override.displayName }}
                </p>
                <p v-if="translator.override.avatarProvider">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.avatarProvider') }}:</strong>
                    {{ $t(`profile.creditOverrides.avatarProviders.${translator.override.avatarProvider}`) }}
                    <template v-if="approvedAvatarAccountName"> ({{ approvedAvatarAccountName }}) </template>
                    <template v-else-if="translator.override.avatarId"> ({{ translator.override.avatarId }}) </template>
                </p>
                <p v-if="translator.override.url">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.url') }}:</strong>
                    {{ translator.override.url }}
                </p>
                <p>
                    <strong>{{ $t('profile.creditOverrides.visibility') }}:</strong>
                    {{
                        translator.override.hide
                            ? $t('profile.creditOverrides.approvedValues.hidden')
                            : $t('profile.creditOverrides.approvedValues.visible')
                    }}
                </p>
            </template>
        </HtAlert>

        <HtFormControl
            v-if="allTranslators.length > 1"
            :id="`update-method-${translator.id}`"
            :label="$t('profile.creditOverrides.updateMethodLabel')"
        >
            <HtFormRadio
                :id="`update-method-${translator.id}-edit`"
                :name="`update-method-${translator.id}`"
                value="edit"
                :label="$t('profile.creditOverrides.updateMethodEditLabel')"
                :checked="selectedUpdateMethod === 'edit'"
                @change="selectedUpdateMethod = 'edit'"
            />
            <HtFormRadio
                :id="`update-method-${translator.id}-copy`"
                :name="`update-method-${translator.id}`"
                value="copy"
                :label="$t('profile.creditOverrides.updateMethodCopyLabel')"
                :checked="selectedUpdateMethod === 'copy'"
                @change="selectedUpdateMethod = 'copy'"
            />
            <template #message>
                <FormMessage
                    type="description"
                    class="mt-1"
                    :message="$t('profile.creditOverrides.updateMethodDescription')"
                />
            </template>
        </HtFormControl>
        <HtCollapsible v-if="allTranslators.length > 1" :visible="selectedUpdateMethod === 'copy'">
            <TranslationCreditOverrideEntryCopyForm
                :translator="translator"
                :all-translators="allTranslators"
                :owner-crowdin-user-id="ownerCrowdinUserId"
            />
        </HtCollapsible>
        <HtCollapsible :visible="selectedUpdateMethod === 'edit'">
            <TranslationCreditOverrideEntryEditForm
                :translator="translator"
                :crowdin-users="crowdinUsers"
                :discord-users="discordUsers"
                :owner-crowdin-user="ownerCrowdinUser"
            />
        </HtCollapsible>

        <div v-if="translator.override !== null" class="credit-override-delete mt-3">
            <HtButton
                color="danger"
                :icon-start="faTrash"
                :pressed="confirmingDelete"
                :disabled="confirmingDelete"
                @click="confirmingDelete = true"
            >
                {{ $t('profile.creditOverrides.deleteOverride') }}
            </HtButton>
            <HtCollapsible :visible="confirmingDelete">
                <p class="mb-3">
                    {{ $t('profile.creditOverrides.deleteOverrideConfirm') }}
                </p>

                <div>
                    <HtButton class="me-3" :icon-start="faTimes" @click="confirmingDelete = false">
                        {{ $t('actions.cancel') }}
                    </HtButton>

                    <HtButton
                        color="danger"
                        :disabled="deleteForm.processing"
                        :aria-busy="deleteForm.processing ? 'true' : undefined"
                        :icon-start="faTrash"
                        @click="deleteOverride"
                    >
                        {{ $t('actions.confirm') }}
                    </HtButton>
                </div>
            </HtCollapsible>
        </div>
    </HtCardFormsSection>
</template>
