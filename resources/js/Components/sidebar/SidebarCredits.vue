<script setup lang="ts">
import DeveloperCredit from '@/Components/sidebar/DeveloperCredit.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { GITHUB_REPO_URL } from '@/utils/app';
import { faGithub, faOsi } from '@fortawesome/free-brands-svg-icons';
import { faBan, faCode, faHeartPulse, faInfo, faUser } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { usePage } from '@inertiajs/vue3';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';

const page = usePage();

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
    </section>
</template>
