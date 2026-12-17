<script setup lang="ts">
import HtAvatar from '@/Reusable/HtAvatar.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { DEVELOPER_NAME } from '@/utils/app';
import { usePage } from '@inertiajs/vue3';

const page = usePage();
</script>

<template>
    <HtExternalLink class="developer-credit" :href="page.props.developerCredit?.url ?? page.props.developerUrl ?? ''">
        <div class="developer-avatar">
            <HtAvatar :src="page.props.developerCredit?.avatarUrl ?? page.props.developerAvatarUrl" />
        </div>
        <span class="developer-name">{{ page.props.developerCredit?.name || DEVELOPER_NAME }}</span>
    </HtExternalLink>
</template>
