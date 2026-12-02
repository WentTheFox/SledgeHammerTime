<script setup lang="ts">
import UserInfo from '@/Components/UserInfo.vue';
import { computed } from 'vue';

export interface TranslatorCreditOverride {
    displayName: string | null;
    avatarProvider: string | null;
    avatarId: string | null;
    avatarUrl: string | null;
    url: string | null;
    hide: boolean;
}

export interface TranslatorCreditOverrideProposal {
    displayName: string | null;
    avatarProvider: string | null;
    avatarId: string | null;
    url: string | null;
    rejectedAt: string | null;
}

export interface Translator {
    id: string;
    languageCode: string;
    translated: number;
    approved: number;
    voted: number;
    override: TranslatorCreditOverride | null;
    proposal: TranslatorCreditOverrideProposal | null;
}

export interface CrowdinUser {
    id: number;
    fullName?: string | null;
    username: string;
    avatarUrl: string | null;
    url: string;
    translators?: Translator[];
}

export interface CrowdinUserInfoProps extends CrowdinUser {
    avatarOnly?: boolean;
}

const props = defineProps<CrowdinUserInfoProps>();

const displayName = computed(() => props.fullName || props.username);
</script>

<template>
    <UserInfo
        class="crowdin-user-info"
        :name="displayName"
        service="Crowdin"
        :avatar-url="avatarUrl ?? ''"
        :stale="false"
        :avatar-only="avatarOnly"
    >
        <span class="full-name">{{ displayName }}</span>
        <template v-if="fullName">
            <span class="username">({{ username }})</span>
        </template>
    </UserInfo>
</template>
