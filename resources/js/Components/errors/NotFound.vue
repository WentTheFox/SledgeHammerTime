<script setup lang="ts">
import UsefulLinkItem from '@/Components/home/UsefulLinkItem.vue';
import UsefulLinksCard from '@/Components/home/UsefulLinksCard.vue';
import Layout from '@/Layouts/DefaultLayout.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { faDiscord } from '@fortawesome/free-brands-svg-icons';
import notFoundApp from '@img/not-found-suggestions/app.png';
import notFoundPicker from '@img/not-found-suggestions/picker.png';
import { Head, usePage } from '@inertiajs/vue3';

const page = usePage();
</script>

<template>
    <Head :title="$t('global.notFound.heading')" />

    <Layout>
        <HtAlert type="warning" :closable="false">
            <template #title>
                {{ $t('global.notFound.heading') }}
            </template>
            <template #text>
                {{ $t('global.notFound.content') }}
            </template>
        </HtAlert>

        <UsefulLinksCard :justify-center="true">
            <template #header>
                <h2 class="lead-text mb-2">
                    {{ $t('global.notFound.suggestions.heading') }}
                </h2>
                <p class="lead-text">
                    {{ $t('global.notFound.suggestions.description') }}
                </p>
            </template>

            <UsefulLinkItem
                :name="$t('global.notFound.suggestions.picker')"
                :desc="$t('global.seoDescription')"
                :href="page.props.homeUrl ?? '/'"
                is-local
                :image="notFoundPicker"
            />
            <UsefulLinkItem
                :name="$t('botInfo.heading')"
                :desc="$t('global.notFound.suggestions.botInfoDescription')"
                :href="`${page.props.homeUrl ?? ''}/app`"
                is-local
                :image="notFoundApp"
            />

            <template v-if="page.props.discordInviteUrl" #footer>
                <div class="mt-3 text-center">
                    <p class="mb-2">
                        {{ $t('global.notFound.suggestions.discordCta') }}
                    </p>
                    <HtLinkButton
                        :href="page.props.discordInviteUrl"
                        :icon-start="faDiscord"
                        :external="true"
                        color="primary"
                    >
                        {{ $t('global.notFound.suggestions.discordButton') }}
                    </HtLinkButton>
                </div>
            </template>
        </UsefulLinksCard>

        <p v-if="page.props.traceId" class="trace-id">Trace ID: <code>{{ page.props.traceId }}</code></p>
    </Layout>
</template>
