<script setup lang="ts">
import UserInfo from '@/Components/UserInfo.vue';

export interface GithubUserInfoProps {
    id: number;
    login: string;
    name: string | null;
    url: string;
    avatarUrl: string;
}

defineProps<GithubUserInfoProps>();
</script>

<template>
    <UserInfo class="github-user-info" :name="name || login" service="GitHub" :avatar-url="avatarUrl" :stale="false">
        <span class="full-name">{{ name || login }}</span>
        <template v-if="name">
            <span class="username">({{ login }})</span>
        </template>
    </UserInfo>
</template>
