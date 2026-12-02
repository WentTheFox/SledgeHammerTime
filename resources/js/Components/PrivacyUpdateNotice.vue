<script setup lang="ts">
import { useLanguageParams } from '@/composables/useLanguageParams';
import { localSettingsInject } from '@/injection-keys';
import HtAlert from '@/Reusable/HtAlert.vue';
import { PRIVACY_UPDATE_DATE_ISO } from '@/utils/app';
import { shouldShowPrivacyNotice } from '@/utils/legal';
import { route } from '@/utils/route';
import { Link } from '@inertiajs/vue3';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { computed, inject, onMounted, ref } from 'vue';

const settings = inject(localSettingsInject);
const languageParams = useLanguageParams();
const mounted = ref(false);

/**
 * Shown on every page until it is dismissed. The dismissal time is stored, so a later policy update (a newer
 * PRIVACY_UPDATE_DATE_ISO) makes it appear again for everyone who dismissed it before that.
 */
const visible = computed(() => {
    // Rendered only after mounting, as the stored dismissal is not available during SSR (it would flash or mismatch)
    if (!mounted.value) {
        return false;
    }

    return shouldShowPrivacyNotice(settings?.privacyNoticeDismissedAt ?? null, PRIVACY_UPDATE_DATE_ISO);
});

const dismiss = () => settings?.setPrivacyNoticeDismissedAt(new Date().toISOString());

onMounted(() => {
    mounted.value = true;
});
</script>

<template>
    <HtAlert v-if="visible" type="info" compact-inline class="mb-3" @close="dismiss">
        <template #title>
            {{ $t('global.privacyUpdated.title') }}
        </template>
        <template #text>
            <Trans i18n-key="global.privacyUpdated.body">
                <template #t1="{ text }">
                    <Link :href="route('static_pages.legal', languageParams())">
                        {{ text }}
                    </Link>
                </template>
            </Trans>
        </template>
    </HtAlert>
</template>
