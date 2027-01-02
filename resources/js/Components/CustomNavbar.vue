<script setup lang="ts">
import { useLanguageParams } from '@/composables/useLanguageParams';
import { localSettingsInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtHeader from '@/Reusable/HtHeader.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { pageIcons, PageName } from '@/utils/pages';
import { route } from '@/utils/route';
import { faBars } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { usePage } from '@inertiajs/vue3';
import { computed, inject } from 'vue';

const localSettingsValue = inject(localSettingsInject);
const isOpen = computed(() => Boolean(localSettingsValue?.sidebarOpen));
const isOnRight = computed(() => Boolean(localSettingsValue?.rawSidebarOnRight));

const page = usePage();
const languageParams = useLanguageParams();
const isHome = computed(() => page.component === 'Picker');
</script>

<template>
    <HtHeader :swap-slots="isOnRight">
        <template #left>
            <HtButton
                v-if="localSettingsValue"
                color="primary"
                :disabled="isOpen"
                @click="localSettingsValue.setSidebarOpen(true)"
            >
                <FontAwesomeIcon :icon="faBars" />
            </HtButton>
        </template>
        <template #right>
            <HtLinkButton
                v-if="!isHome"
                :href="route(PageName.Home, languageParams())"
                :icon-start="pageIcons[PageName.Home]"
                class="header-home-button"
                :title="$t('actions.home')"
            >
                {{ $t('actions.home') }}
            </HtLinkButton>
        </template>
    </HtHeader>
</template>
