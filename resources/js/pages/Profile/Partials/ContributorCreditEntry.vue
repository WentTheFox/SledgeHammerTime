<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtBadge from '@/Reusable/HtBadge.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtCardFormsSection from '@/Reusable/HtCardFormsSection.vue';
import HtCollapsible from '@/Reusable/HtCollapsible.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormControlGroup from '@/Reusable/HtFormControlGroup.vue';
import HtFormRadio from '@/Reusable/HtFormRadio.vue';
import HtFormSubmitButton from '@/Reusable/HtFormSubmitButton.vue';
import HtInput from '@/Reusable/HtInput.vue';
import type { ContributorCredit } from '@/model/contributor-credit';
import { DEVELOPER_NAME } from '@/utils/app';
import { route } from '@/utils/route';
import {
    faAddressCard,
    faClockRotateLeft,
    faEnvelopeCircleCheck,
    faEye,
    faLink,
    faTimes,
    faTrash,
} from '@fortawesome/free-solid-svg-icons';
import { useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import AvatarProviderSelect from './AvatarProviderSelect.vue';

const props = defineProps<{
    credit: ContributorCredit;
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
}>();

const source = props.credit.proposal ?? props.credit.override;
const form = useForm({
    displayName: source?.displayName ?? null,
    avatarProvider: source?.avatarProvider ?? null,
    avatarId: source?.avatarId ?? null,
    url: source?.url ?? null,
    hide: props.credit.override?.hide ?? false,
});
form.transform((data) => ({
    display_name: data.displayName || null,
    avatar_provider: data.avatarId ? data.avatarProvider : null,
    avatar_id: data.avatarProvider ? data.avatarId : null,
    url: data.url || null,
    hide: data.hide,
}));
// Errors come back under the names the server validated
const errors = computed(() => form.errors as Record<string, string | undefined>);

const cancelForm = useForm({});
const deleteForm = useForm({});
const confirmingDelete = ref(false);

const isRejected = computed(() => props.credit.proposal?.rejectedAt != null);
const pendingReview = computed(() => props.credit.proposal !== null && !isRejected.value);

const values = computed(() => {
    const hasAvatar = Boolean(form.avatarProvider && form.avatarId);
    return {
        displayName: form.displayName || null,
        avatarProvider: hasAvatar ? form.avatarProvider : null,
        avatarId: hasAvatar ? form.avatarId : null,
        url: form.url || null,
    };
});

const fields = ['displayName', 'avatarProvider', 'avatarId', 'url'] as const;

const hasChanges = computed(
    () =>
        form.hide !== (props.credit.override?.hide ?? false) ||
        fields.some((field) => values.value[field] !== (props.credit.override?.[field] ?? null)),
);

// Taking values away never needs a review, only adding or changing them does
const bypassesApproval = computed(() => {
    const approved = props.credit.override;
    const avatarIsNew =
        values.value.avatarProvider !== null &&
        (values.value.avatarProvider !== (approved?.avatarProvider ?? null) ||
            values.value.avatarId !== (approved?.avatarId ?? null));
    return (
        !avatarIsNew &&
        (values.value.displayName === null || values.value.displayName === (approved?.displayName ?? null)) &&
        (values.value.url === null || values.value.url === (approved?.url ?? null))
    );
});

const routeParams = computed(() => ({ github_id: props.credit.id }));
const visitOptions = { preserveScroll: true, preserveState: false };

const submit = () => {
    form.put(route('contributor_credits.upsert', routeParams.value), visitOptions);
};
const cancelProposal = () => {
    cancelForm.delete(route('contributor_credits.cancel_proposal', routeParams.value), visitOptions);
};
const deleteOverride = () => {
    deleteForm.delete(route('contributor_credits.destroy', routeParams.value), visitOptions);
};
</script>

<template>
    <HtCardFormsSection>
        <template #header>
            {{ credit.login }}
            <HtBadge
                v-if="credit.override || credit.proposal"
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
            v-if="credit.override !== null"
            type="info"
            class="credit-override-approved-values"
            :closable="false"
        >
            <template #title>
                {{ $t('profile.creditOverrides.currentlyApproved') }}
            </template>
            <template #text>
                <p v-if="credit.override.displayName">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.displayName') }}:</strong>
                    {{ credit.override.displayName }}
                </p>
                <p v-if="credit.override.avatarProvider">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.avatarProvider') }}:</strong>
                    {{ $t(`profile.creditOverrides.avatarProviders.${credit.override.avatarProvider}`) }}
                </p>
                <p v-if="credit.override.url">
                    <strong>{{ $t('profile.creditOverrides.approvedValues.url') }}:</strong>
                    {{ credit.override.url }}
                </p>
                <p v-if="!credit.isDeveloper">
                    <strong>{{ $t('profile.creditOverrides.visibility') }}:</strong>
                    {{
                        credit.override.hide
                            ? $t('profile.creditOverrides.approvedValues.hidden')
                            : $t('profile.creditOverrides.approvedValues.visible')
                    }}
                </p>
            </template>
        </HtAlert>

        <form @submit.prevent="submit">
            <HtFormControlGroup :vertical="true">
                <HtFormControl
                    :id="`contributor-displayName-${credit.id}`"
                    :label="$t('profile.creditOverrides.displayName')"
                    :label-icon="faAddressCard"
                >
                    <HtInput
                        v-model="form.displayName"
                        type="text"
                        :placeholder="credit.isDeveloper ? DEVELOPER_NAME : credit.name || credit.login"
                        :disabled="pendingReview || form.processing"
                        :maxlength="255"
                    />
                    <template #message>
                        <FormMessage type="error" class="mt-2" :message="errors.display_name" />
                    </template>
                </HtFormControl>

                <AvatarProviderSelect
                    v-model:provider="form.avatarProvider"
                    v-model:id="form.avatarId"
                    :translator-id="`contributor-${credit.id}`"
                    :crowdin-users="crowdinUsers"
                    :discord-users="discordUsers"
                    :default-label="$t('profile.contributorCredits.defaultAvatar')"
                    :disabled="pendingReview || form.processing"
                    :errors="errors"
                />

                <HtFormControl
                    :id="`contributor-url-${credit.id}`"
                    :label="$t('profile.creditOverrides.url')"
                    :label-icon="faLink"
                    :full-width="true"
                >
                    <HtInput
                        :id="`contributor-url-${credit.id}`"
                        v-model="form.url"
                        type="url"
                        :placeholder="credit.isDeveloper ? undefined : credit.url"
                        :disabled="pendingReview || form.processing"
                        :maxlength="255"
                        :full-width="true"
                    />
                    <template #message>
                        <FormMessage type="error" class="mt-2" :message="errors.url" />
                    </template>
                </HtFormControl>

                <HtFormControl
                    v-if="!credit.isDeveloper"
                    :id="`contributor-hide-${credit.id}-visible`"
                    :label="$t('profile.creditOverrides.visibility')"
                    :label-icon="faEye"
                >
                    <HtFormRadio
                        :id="`contributor-hide-${credit.id}-visible`"
                        :name="`contributor-hide-${credit.id}`"
                        :label="$t('profile.creditOverrides.approvedValues.visible')"
                        :checked="!form.hide"
                        :disabled="form.processing"
                        @change="form.hide = false"
                    />
                    <HtFormRadio
                        :id="`contributor-hide-${credit.id}-hidden`"
                        :name="`contributor-hide-${credit.id}`"
                        :label="$t('profile.creditOverrides.approvedValues.hidden')"
                        :checked="form.hide"
                        :disabled="form.processing"
                        @change="form.hide = true"
                    />
                </HtFormControl>
            </HtFormControlGroup>

            <FormMessage type="error" class="mt-2" :message="errors.proposal" />

            <HtFormSubmitButton
                :id="`submit-contributor-credit-${credit.id}`"
                type="submit"
                color="primary"
                :loading="form.processing"
                :save-text="bypassesApproval ? undefined : $t('profile.creditOverrides.submit')"
                :save-icon="bypassesApproval ? undefined : faEnvelopeCircleCheck"
                :success-text="
                    bypassesApproval
                        ? $t('profile.creditOverrides.saveHideSuccess')
                        : $t('profile.creditOverrides.saveSuccess')
                "
                :disabled="!hasChanges || (pendingReview && !bypassesApproval)"
                :form="form"
            >
                <HtButton
                    v-if="credit.proposal !== null"
                    type="button"
                    color="warning"
                    :loading="cancelForm.processing"
                    :icon-start="faClockRotateLeft"
                    @click="cancelProposal"
                >
                    {{ $t('profile.creditOverrides.cancel') }}
                </HtButton>
            </HtFormSubmitButton>
        </form>

        <div v-if="credit.override !== null" class="credit-override-delete mt-3">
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
                    {{ $t('profile.contributorCredits.deleteOverrideConfirm') }}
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
