<script setup lang="ts">
import { useCrowdinData } from '@/composables/useCrowdinData';
import CustomFlag from '@/Components/CustomFlag.vue';
import { currentLanguageInject } from '@/injection-keys';
import HtButton from '@/Reusable/HtButton.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import HtProgress from '@/Reusable/HtProgress.vue';
import type { ProgressBarProps } from '@/Reusable/HtProgressBar.vue';
import { fallbackTranslationCompletionData } from '@/utils/crowdin';
import { pathInLanguage } from '@/utils/language-path';
import { AvailableLanguage, LANGUAGES, LatestLanguageConfigType } from '@/utils/language-settings';
import { faCaretDown, faCaretUp, faLanguage, faLifeRing } from '@fortawesome/free-solid-svg-icons';
import { router, usePage } from '@inertiajs/vue3';
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { computed, inject, onMounted, ref } from 'vue';
import { Tippy } from 'vue-tippy';

// Source languages need no translators
const noTranslationsNeededLanguages = new Set(['en', 'en-GB', 'hu']);

const page = usePage();
const { tag } = useTranslation();
// The list is not server-rendered: hydrating stale HTML against a newer set of languages
// updates the labels but not the flag classes
const listMounted = ref(false);
const currentLanguage = inject(currentLanguageInject);
const search = ref('');

const sortedLanguages = computed(() =>
    (Object.entries(LANGUAGES) as [AvailableLanguage, LatestLanguageConfigType][])
        .filter(([language]) => page.props.languageRoutes && language in page.props.languageRoutes)
        .sort(([, a], [, b]) => a.nativeName.localeCompare(b.nativeName, tag())),
);

const displayContributionHints = computed(() => !noTranslationsNeededLanguages.has(tag()));

const crowdinData = useCrowdinData();
const progress = computed(() => crowdinData.value?.progress ?? fallbackTranslationCompletionData);

const progressBars = computed<ProgressBarProps[]>(() => {
    if (!displayContributionHints.value || progress.value.approval === 100) {
        return [];
    }

    if (progress.value.approval === progress.value.translation) {
        return [{ progress: progress.value.approval, color: 'approval' }];
    }

    return [
        { progress: progress.value.translation, color: 'translation' },
        { progress: progress.value.approval, color: 'approval' },
    ];
});

const languageHref = (language: AvailableLanguage) => {
    const segment = page.props.languageRoutes?.[language];

    return `${pathInLanguage(page.url, page.props.languageRoutes ?? {}, segment)}${search.value}`;
};

const contributeUrl = computed(() => {
    const projectId = page.props.app?.crowdinProjectId;
    return projectId
        ? `https://crowdin.com/project/${projectId}/${currentLanguage?.value.languageConfig?.crowdinLocale || tag()}`
        : null;
});

onMounted(() => {
    listMounted.value = true;
    search.value = window.location.search;
    return router.on('success', () => {
        search.value = window.location.search;
    });
});
</script>

<template>
    <div class="language-selector">
        <div
            v-if="currentLanguage?.languageConfig"
            class="language-info"
            :dir="currentLanguage.languageConfig.rtl ? 'rtl' : 'ltr'"
        >
            <div class="language-flag">
                <CustomFlag
                    :country="currentLanguage.languageConfig.countryCode"
                    :custom-flag="currentLanguage.languageConfig.customFlag"
                />
            </div>
            <div class="language-name">
                {{ currentLanguage.languageConfig.nativeName }}
            </div>
        </div>
        <div v-if="displayContributionHints && progress.approval < 100" class="language-progress mb-2">
            <p class="mb-1">
                {{ $t('global.incompleteTranslations') }}
            </p>
            <HtProgress :bars="progressBars" />
        </div>
        <div class="language-controls">
            <div class="change-language-button-wrap">
                <Tippy content-class="language-list" trigger="click" :interactive="true" :arrow="false">
                    <template #default="{ state }">
                        <HtButton
                            :full-width="true"
                            class="change-language-button"
                            :icon-start="faLanguage"
                            :icon-end="state.isVisible ? faCaretDown : faCaretUp"
                            justify="center"
                            :pressed="state.isVisible"
                        >
                            <span>{{ $t('global.changeLanguage') }}</span>
                        </HtButton>
                    </template>
                    <template #content>
                        <nav v-if="listMounted" class="nav">
                            <a
                                v-for="[language, config] in sortedLanguages"
                                :key="language"
                                :href="languageHref(language)"
                                :class="['language-link nav-link', { current: language === tag() }]"
                                :dir="config.rtl ? 'rtl' : 'ltr'"
                            >
                                <span class="language-flag">
                                    <CustomFlag :country="config.countryCode" :custom-flag="config.customFlag" />
                                </span>
                                <span class="language-name">{{ config.nativeName }}</span>
                            </a>
                        </nav>
                    </template>
                </Tippy>
            </div>
            <HtLinkButton
                v-if="displayContributionHints && contributeUrl"
                color="success"
                class="contribute-button"
                :icon-start="faLifeRing"
                :href="contributeUrl"
                :external="true"
                :target-blank="true"
            >
                <span>{{ $t('global.contributeTranslations') }}</span>
            </HtLinkButton>
        </div>
    </div>
</template>
