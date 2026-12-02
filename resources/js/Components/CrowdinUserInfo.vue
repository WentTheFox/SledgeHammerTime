<script setup lang="ts">
import UserInfo from '@/Components/UserInfo.vue';
import { computed } from 'vue';

export interface CrowdinUser {
    id: number;
    fullName?: string | null;
    username: string;
    avatarUrl: string | null;
    url: string;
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
