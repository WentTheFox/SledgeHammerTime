<script setup lang="ts">
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { useUserInfo } from '@/composables/useUserInfo';
import { postToOtherSite } from '@/utils/site-switch';
import { faRightLeft } from '@fortawesome/free-solid-svg-icons';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

const page = usePage();
// Both sites have the same routes, so the visitor stays on the page they were looking at
const otherSiteUrl = computed(() => 'https://beta.hammertime.cyou' + page.url);
const { user } = useUserInfo();

// Someone who is signed in arrives signed in. Without that, or when it fails, the link is followed as it is.
const onClick = async (event: MouseEvent) => {
    if (!user.value || event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;

    event.preventDefault();
    if (!(await postToOtherSite(page.url))) {
        window.location.assign(otherSiteUrl.value);
    }
};
</script>

<template>
    <HtLinkButton
        class="site-switch full-width justify-center"
        color="warning"
        :href="otherSiteUrl"
        :external="true"
        :target-blank="false"
        :icon-start="faRightLeft"
        @click="onClick"
    >
        {{ $t('global.siteSwitch.toOld') }}
    </HtLinkButton>
</template>
