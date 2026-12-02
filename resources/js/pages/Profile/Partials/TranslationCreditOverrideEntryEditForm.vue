<script setup lang="ts">
import type { CrowdinUserInfoProps, Translator } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormControlGroup from '@/Reusable/HtFormControlGroup.vue';
import HtFormRadio from '@/Reusable/HtFormRadio.vue';
import HtFormSubmitButton from '@/Reusable/HtFormSubmitButton.vue';
import HtInput from '@/Reusable/HtInput.vue';
import { route } from '@/utils/route';
import {
    faAddressCard,
    faClockRotateLeft,
    faEnvelopeCircleCheck,
    faEye,
    faLink,
} from '@fortawesome/free-solid-svg-icons';
import { useForm } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';
import AvatarProviderSelect from './AvatarProviderSelect.vue';

const props = defineProps<{
    translator: Translator;
    ownerCrowdinUser: CrowdinUserInfoProps | undefined;
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
}>();

const ownerCrowdinUserId = computed(() => (props.ownerCrowdinUser ? String(props.ownerCrowdinUser.id) : null));

// A pending or rejected proposal shows what was asked for, otherwise the approved values
const source = computed(() => props.translator.proposal ?? props.translator.override);

const initialValues = computed(() => ({
    displayName: source.value?.displayName ?? null,
    avatarProvider: source.value?.avatarProvider ?? null,
    avatarId: source.value?.avatarId ?? null,
    url: source.value?.url ?? null,
    hide: props.translator.override?.hide ?? false,
}));
const editForm = useForm(initialValues.value);
watch(initialValues, (values) => {
    editForm.defaults(values);
    editForm.reset();
});

editForm.transform((data) => {
    // The account's own Crowdin picture is what is shown without an override, so it is not stored as one
    const isDefaultCrowdin =
        ownerCrowdinUserId.value !== null &&
        data.avatarProvider === 'crowdin' &&
        data.avatarId === ownerCrowdinUserId.value;
    return {
        display_name: data.displayName,
        avatar_provider: isDefaultCrowdin ? null : data.avatarProvider,
        avatar_id: isDefaultCrowdin ? null : data.avatarId,
        url: data.url,
        hide: data.hide,
    };
});

const cancelForm = useForm({});
// Errors come back under the names the server validated
const errors = computed(() => editForm.errors as Record<string, string | undefined>);

const isRejected = computed(() => props.translator.proposal?.rejectedAt != null);
const pendingReview = computed(() => props.translator.proposal !== null && !isRejected.value);

const isDefaultCrowdinAvatar = computed(
    () =>
        ownerCrowdinUserId.value !== null &&
        editForm.avatarProvider === 'crowdin' &&
        editForm.avatarId === ownerCrowdinUserId.value,
);
const effectiveProvider = computed(() => (isDefaultCrowdinAvatar.value ? null : editForm.avatarProvider));
const effectiveId = computed(() => (isDefaultCrowdinAvatar.value ? null : editForm.avatarId));

const approved = computed(() => props.translator.override);
const contentUnchanged = computed(
    () =>
        (editForm.displayName || null) === (approved.value?.displayName ?? null) &&
        effectiveProvider.value === (approved.value?.avatarProvider ?? null) &&
        effectiveId.value === (approved.value?.avatarId ?? null) &&
        (editForm.url || null) === (approved.value?.url ?? null),
);
const hasChanges = computed(() => !contentUnchanged.value || editForm.hide !== (approved.value?.hide ?? false));
const isHideOnlyChange = computed(() => contentUnchanged.value && editForm.hide !== (approved.value?.hide ?? false));
const isBlankSubmission = computed(() => !editForm.displayName && !effectiveProvider.value && !editForm.url);

// Taking values away never needs a review, only adding or changing them does
const isDeletionOnlyChange = computed(() => {
    const isNew = (value: string | null, stored: string | null | undefined) => !!value && value !== (stored ?? null);
    return (
        !isNew(editForm.displayName, approved.value?.displayName) &&
        !isNew(editForm.url, approved.value?.url) &&
        !(
            effectiveProvider.value !== null &&
            (effectiveProvider.value !== (approved.value?.avatarProvider ?? null) ||
                effectiveId.value !== (approved.value?.avatarId ?? null))
        )
    );
});

const lastSubmitBypassedApproval = ref<boolean | null>(null);
const bypassesApproval = computed(
    () =>
        lastSubmitBypassedApproval.value ??
        (isHideOnlyChange.value || isBlankSubmission.value || isDeletionOnlyChange.value),
);

const routeParams = computed(() => ({
    crowdin_user: ownerCrowdinUserId.value ?? '',
    language_code: props.translator.languageCode,
}));

const submit = () => {
    lastSubmitBypassedApproval.value = bypassesApproval.value;
    editForm.put(route('credit_overrides.upsert', routeParams.value), { preserveScroll: true, preserveState: false });
};

const cancelProposal = () => {
    cancelForm.delete(route('credit_overrides.cancel_proposal', routeParams.value), {
        preserveScroll: true,
        preserveState: false,
    });
};

watch(
    () => editForm.recentlySuccessful,
    (recentlySuccessful) => {
        if (!recentlySuccessful) lastSubmitBypassedApproval.value = null;
    },
);
</script>

<template>
    <form @submit.prevent="submit">
        <HtFormControlGroup :vertical="true">
            <HtFormControl
                :id="`displayName-${translator.id}`"
                :label="$t('profile.creditOverrides.displayName')"
                :label-icon="faAddressCard"
            >
                <HtInput
                    v-model="editForm.displayName"
                    type="text"
                    :placeholder="ownerCrowdinUser?.fullName ?? ownerCrowdinUser?.username"
                    :disabled="pendingReview || editForm.processing"
                    :maxlength="255"
                />
                <template #message>
                    <FormMessage type="error" class="mt-2" :message="errors.display_name" />
                </template>
            </HtFormControl>

            <AvatarProviderSelect
                v-model:provider="editForm.avatarProvider"
                v-model:id="editForm.avatarId"
                :translator-id="translator.id"
                :crowdin-users="crowdinUsers"
                :discord-users="discordUsers"
                :default-crowdin-id="ownerCrowdinUserId ?? undefined"
                :disabled="pendingReview || editForm.processing"
                :errors="errors"
            />

            <HtFormControl
                :id="`url-${translator.id}`"
                :label="$t('profile.creditOverrides.url')"
                :label-icon="faLink"
                :full-width="true"
            >
                <HtInput
                    :id="`url-${translator.id}`"
                    v-model="editForm.url"
                    type="url"
                    :placeholder="ownerCrowdinUser?.url"
                    :disabled="pendingReview || editForm.processing"
                    :maxlength="255"
                    :full-width="true"
                />
                <template #message>
                    <FormMessage type="error" class="mt-2" :message="errors.url" />
                </template>
            </HtFormControl>

            <HtFormControl
                :id="`hide-${translator.id}-visible`"
                :label="$t('profile.creditOverrides.visibility')"
                :label-icon="faEye"
            >
                <HtFormRadio
                    :id="`hide-${translator.id}-visible`"
                    :name="`hide-${translator.id}`"
                    :label="$t('profile.creditOverrides.approvedValues.visible')"
                    :checked="!editForm.hide"
                    :disabled="editForm.processing"
                    @change="editForm.hide = false"
                />
                <HtFormRadio
                    :id="`hide-${translator.id}-hidden`"
                    :name="`hide-${translator.id}`"
                    :label="$t('profile.creditOverrides.approvedValues.hidden')"
                    :checked="editForm.hide"
                    :disabled="editForm.processing"
                    @change="editForm.hide = true"
                />
            </HtFormControl>
        </HtFormControlGroup>

        <FormMessage type="error" class="mt-2" :message="errors.proposal" />

        <HtFormSubmitButton
            :id="`submit-override-${translator.id}`"
            type="submit"
            color="primary"
            :loading="editForm.processing"
            :save-text="bypassesApproval ? undefined : $t('profile.creditOverrides.submit')"
            :save-icon="bypassesApproval ? undefined : faEnvelopeCircleCheck"
            :success-text="
                bypassesApproval
                    ? $t('profile.creditOverrides.saveHideSuccess')
                    : $t('profile.creditOverrides.saveSuccess')
            "
            :disabled="!hasChanges || (pendingReview && !bypassesApproval)"
            :form="editForm"
        >
            <HtButton
                v-if="translator.proposal !== null"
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
</template>
