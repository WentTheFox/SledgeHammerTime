<script setup lang="ts">
import UserInfo from '@/Components/UserInfo.vue';

export interface DiscordUserInfoProps {
    id: string;
    name: string;
    avatarUrl: string;
    discriminator: string;
}

defineProps<DiscordUserInfoProps>();
</script>

<template>
    <UserInfo class="discord-user-info" :name="name" :avatar-url="avatarUrl" service="Discord" :stale="false">
        <span class="user-name">{{ name }}</span>
    </UserInfo>
</template>
