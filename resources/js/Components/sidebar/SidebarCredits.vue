<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { useCrowdinData } from '@/composables/useCrowdinData';
import { useLanguageParams } from '@/composables/useLanguageParams';
import ContributorCredits from '@/Components/sidebar/ContributorCredits.vue';
import DeveloperCredit from '@/Components/sidebar/DeveloperCredit.vue';
import TranslationCredits from '@/Components/sidebar/TranslationCredits.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { GITHUB_REPO_URL } from '@/utils/app';
import { route } from '@/utils/route';
import { faGithub, faOsi } from '@fortawesome/free-brands-svg-icons';
import {
    faBan,
    faCode,
    faCodeBranch,
    faFileContract,
    faHeartPulse,
    faInfo,
    faLanguage,
    faUser,
} from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { Trans, useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { computed } from 'vue';

const page = usePage();
const crowdinData = useCrowdinData();
const languageParams = useLanguageParams();
const { tag } = useTranslation();

const translationCredits = computed(() => {
    const credits = crowdinData.value?.credits;
    if (!credits || credits.length === 0) {
        return null;
    }

    return [...credits].sort((a, b) => a.displayName.localeCompare(b.displayName, tag()));
});

const libraries = [
    ['https://fontawesome.com/license/free', 'fontAwesomeFree'],
    ['https://laravel.com/', 'laravel'],
    ['https://vuejs.org/', 'vueJs'],
    ['https://date-fns.org/', 'dateFns'],
    ['https://vue-tippy.netlify.app/', 'vueTippy'],
    ['https://github.com/wanasit/chrono', 'chrono'],
    ['https://wentthefox.github.io/HammerTimeCSS/', 'hammerTimeCss'],
] as const;
</script>

<template>
    <section class="credits-section">
        <header>
            <FontAwesomeIcon :icon="faInfo" :fixed-width="true" />
            <span class="ms-1">{{ $t('global.sidebar.credits.title') }}</span>
        </header>
        <div class="credits-block">
            <div class="credits-block-icon">
                <FontAwesomeIcon :icon="faUser" :fixed-width="true" />
            </div>
            <div class="credits-block-content">
                <Trans i18n-key="global.sidebar.credits.developedBy">
                    <template #t1>
                        <DeveloperCredit />
                    </template>
                </Trans>
            </div>
        </div>
        <div v-if="page.props.contributors?.length" class="credits-block" data-testid="contributor-credits">
            <div class="credits-block-icon">
                <FontAwesomeIcon :icon="faCodeBranch" :fixed-width="true" />
            </div>
            <div class="credits-block-content">
                <Trans i18n-key="global.sidebar.credits.contributionsBy">
                    <template #t1>
                        <ContributorCredits :contributors="page.props.contributors" />
                    </template>
                </Trans>
            </div>
        </div>
        <div class="credits-block">
            <div class="credits-block-icon">
                <FontAwesomeIcon :icon="faCode" :fixed-width="true" />
            </div>
            <div class="credits-block-content">
                <Trans i18n-key="global.sidebar.credits.using">
                    <template #t1>
                        <ul class="external-libraries-credit">
                            <li v-for="[href, key] in libraries" :key="key">
                                <HtExternalLink :href="href">
                                    {{ $t(`global.sidebar.credits.${key}`) }}
                                </HtExternalLink>
                            </li>
                        </ul>
                    </template>
                </Trans>
            </div>
        </div>
        <div v-if="translationCredits" class="credits-block">
            <div class="credits-block-icon">
                <FontAwesomeIcon :icon="faLanguage" :fixed-width="true" />
            </div>
            <div class="credits-block-content">
                <Trans i18n-key="global.sidebar.credits.translatedBy">
                    <template #t1>
                        <TranslationCredits :credits="translationCredits" />
                    </template>
                </Trans>
            </div>
        </div>
        <p class="open-source mb-3">
            <FontAwesomeIcon :icon="faOsi" class="me-1" />
            {{ $t('global.sidebar.credits.openSourceSoftware') }}
        </p>
        <p class="view-source mb-3">
            <HtExternalLink :href="GITHUB_REPO_URL">
                <FontAwesomeIcon :icon="faGithub" class="me-1" />
                {{ $t('global.sidebar.credits.viewSourceCode') }}
            </HtExternalLink>
        </p>
        <p class="not-affiliated mb-3">
            <FontAwesomeIcon :icon="faBan" class="me-1" />
            {{ $t('global.sidebar.credits.notAffiliated') }}
        </p>
        <p v-if="page.props.app?.statusPageUrl" class="mb-3">
            <HtExternalLink :href="page.props.app.statusPageUrl">
                <FontAwesomeIcon :icon="faHeartPulse" class="me-1" />
                {{ $t('global.sidebar.credits.status') }}
            </HtExternalLink>
        </p>
        <p>
            <Link :href="route('static_pages.legal', languageParams())">
                <FontAwesomeIcon :icon="faFileContract" class="me-1" />
                {{ $t('global.nav.legal') }}
            </Link>
        </p>
    </section>
</template>
