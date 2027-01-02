<script setup lang="ts">
import { DateTimeLibraryValue } from '@/classes/DateTimeLibraryValue';
import { useLanguageParams } from '@/composables/useLanguageParams';
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { MessageTimestampFormat } from '@/model/message-timestamp-format';
import LegalHeading from '@/pages/Legal/LegalHeading.vue';
import PerformanceOptOutForm from '@/pages/Legal/PerformanceOptOutForm.vue';
import HtCard from '@/Reusable/HtCard.vue';
import NotAffiliated from '@/pages/Legal/NotAffiliated.vue';
import LegalLink from '@/pages/Legal/LegalLink.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { DEVELOPER_NAME } from '@/utils/app';
import { getGdprArticle6Url, LegalSectionIds } from '@/utils/legal';
import { route } from '@/utils/route';
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

defineProps<{
    lastUpdated: DateTimeLibraryValue | undefined;
}>();

const page = usePage();
const languageParams = useLanguageParams();
const developerUrl = computed(() => page.props.developerUrl ?? '');
const gdprArticle6Url = computed(() => getGdprArticle6Url(page.props.languageTag ?? 'en'));
</script>

<template>
    <HtCard class="legal-card">
        <template #header>
            <LegalHeading :id="LegalSectionIds.PRIVACY_POLICY" :level="2">
                {{ $t('legal.privacy.heading') }}
            </LegalHeading>
            <p v-if="lastUpdated">
                <Trans i18n-key="legal.lastUpdated">
                    <template #t1>
                        <TimestampPreview :ts="lastUpdated" :format="MessageTimestampFormat.LONG_DATE" />
                    </template>
                </Trans>
            </p>
        </template>
        <template #default>
            <section class="legal-section">
                <p>
                    <Trans i18n-key="legal.privacy.operator">
                        <template #t0>
                            <HtExternalLink :href="developerUrl">
                                {{ DEVELOPER_NAME }}
                            </HtExternalLink>
                        </template>
                    </Trans>
                </p>
                <p>
                    <NotAffiliated />
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.INFO_COLLECTION" :level="3">
                    {{ $t('legal.privacy.infoCollection.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.infoCollection.pii') }}
                </p>
                <p>
                    {{ $t('legal.privacy.infoCollection.auth') }}
                </p>
                <p>
                    <strong>{{ $t('legal.privacy.infoCollection.linkedAccounts.heading') }}</strong>
                    {{ $t('legal.privacy.infoCollection.linkedAccounts.text') }}
                </p>
                <p>
                    <strong>{{ $t('legal.privacy.infoCollection.publicCredits.heading') }}</strong>
                    {{ $t('legal.privacy.infoCollection.publicCredits.text') }}
                </p>
                <p>
                    <strong>{{ $t('legal.privacy.infoCollection.avatars.heading') }}</strong>
                    {{ $t('legal.privacy.infoCollection.avatars.text') }}
                </p>
                <p>
                    {{ $t('legal.privacy.infoCollection.removal') }}
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.LOG_DATA" :level="3">
                    {{ $t('legal.privacy.logData.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.logData.browserInfo') }}
                </p>
                <p>
                    {{ $t('legal.privacy.logData.thirdParty') }}
                </p>
                <p>
                    {{ $t('legal.privacy.logData.debugging') }}
                </p>
                <p>
                    {{ $t('legal.privacy.logData.noPii') }}
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.PERFORMANCE_MONITORING" :level="3">
                    {{ $t('legal.privacy.performance.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.performance.intro') }}
                </p>
                <p>
                    {{ $t('legal.privacy.performance.serverTraces') }}
                </p>
                <p>
                    <LegalLink i18n-key="legal.privacy.performance.legalBasis" :href="gdprArticle6Url" />
                </p>
                <p>
                    {{ $t('legal.privacy.performance.reporting') }}
                </p>
                <p>
                    {{ $t('legal.privacy.performance.retention') }}
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.PERFORMANCE_MONITORING_OPT_OUT" :level="4">
                    {{ $t('legal.privacy.optOut.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.optOut.intro') }}
                </p>
                <p>
                    {{ $t('legal.privacy.optOut.cookie') }}
                </p>
                <PerformanceOptOutForm />
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.TELEMETRY_STATISTICS" :level="3">
                    {{ $t('legal.privacy.telemetry.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.telemetry.statsCollection') }}
                </p>
                <p>
                    <Trans i18n-key="legal.privacy.telemetry.telemetryOptOut">
                        <template #t1>
                            <Link :href="route('settings.edit', languageParams())">
                                {{ $t('global.nav.botSettings') }}
                            </Link>
                        </template>
                    </Trans>
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.COOKIES" :level="3">
                    {{ $t('legal.privacy.cookies.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.cookies.intro') }}
                </p>
                <p>
                    {{ $t('legal.privacy.cookies.disable') }}
                </p>
                <p>
                    {{ $t('legal.privacy.cookies.session') }}
                </p>
                <p>
                    {{ $t('legal.privacy.cookies.optOut') }}
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.YOUR_RIGHTS" :level="3">
                    {{ $t('legal.privacy.rights.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.rights.intro') }}
                </p>
                <p>
                    <LegalLink
                        i18n-key="legal.privacy.rights.complaint"
                        href="https://www.edpb.europa.eu/about-edpb/about-edpb/members_en"
                    />
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.RIGHT_TO_OBJECT" :level="3">
                    {{ $t('legal.privacy.objection.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.objection.text') }}
                </p>
            </section>

            <section class="legal-section">
                <LegalHeading :id="LegalSectionIds.SECURITY" :level="3">
                    {{ $t('legal.privacy.security.heading') }}
                </LegalHeading>
                <p>
                    {{ $t('legal.privacy.security.noGuarantee') }}
                </p>
                <p>
                    <LegalLink
                        i18n-key="legal.privacy.security.httpsCloudFlare"
                        href="https://www.cloudflare.com/security-policy/"
                    />
                </p>
                <p>
                    {{ $t('legal.privacy.security.breachNotify') }}
                </p>
            </section>
        </template>
    </HtCard>
</template>
