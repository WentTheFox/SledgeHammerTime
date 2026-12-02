<script setup lang="ts">
import { dateTimeLibraryInject, scrollToAnchorInject } from '@/injection-keys';
import ChangesAndRevisions from '@/pages/Legal/ChangesAndRevisions.vue';
import LegalContact from '@/pages/Legal/LegalContact.vue';
import PrivacyPolicy from '@/pages/Legal/PrivacyPolicy.vue';
import TermsAndConditions from '@/pages/Legal/TermsAndConditions.vue';
import { PRIVACY_UPDATE_DATE_ISO, TERMS_UPDATE_DATE_ISO } from '@/utils/app';
import { router } from '@inertiajs/vue3';
import { inject, onMounted, onUnmounted } from 'vue';

const scrollToAnchor = inject(scrollToAnchorInject);
const dtl = inject(dateTimeLibraryInject);

const handleHashChange = () => {
    if (!document || !window) return;

    const anchor = window.location.hash;
    if (!anchor || anchor.length < 2) return;

    scrollToAnchor?.(anchor.substring(1));
};

let cleanupRouterOnHashChange: VoidFunction | undefined;
onMounted(() => {
    handleHashChange();
    window.addEventListener('popstate', handleHashChange);
    cleanupRouterOnHashChange = router.on('success', handleHashChange);
});

onUnmounted(() => {
    window.removeEventListener('popstate', handleHashChange);
    cleanupRouterOnHashChange?.();
});
</script>

<template>
    <PrivacyPolicy :last-updated="dtl?.fromIsoString(PRIVACY_UPDATE_DATE_ISO)" />

    <TermsAndConditions :last-updated="dtl?.fromIsoString(TERMS_UPDATE_DATE_ISO)" />

    <ChangesAndRevisions />

    <LegalContact />
</template>
