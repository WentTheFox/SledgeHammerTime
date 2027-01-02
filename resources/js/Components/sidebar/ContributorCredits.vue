<script setup lang="ts">
import type { GithubUserInfoProps } from '@/Components/GithubUserInfo.vue';
import HtAvatar from '@/Reusable/HtAvatar.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';

defineProps<{
    contributors: GithubUserInfoProps[];
}>();
</script>

<template>
    <div class="translation-credits">
        <HtExternalLink v-for="person in contributors" :key="person.id" class="translator-item" :href="person.url">
            <div class="translator-avatar">
                <HtAvatar :src="person.avatarUrl" />
            </div>
            <span class="translator-name">{{ person.name || person.login }}</span>
        </HtExternalLink>
    </div>
</template>
