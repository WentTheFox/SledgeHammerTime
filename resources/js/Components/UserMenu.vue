<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import { useLanguageParams } from '@/composables/useLanguageParams';
import { useUserInfo } from '@/composables/useUserInfo';
import HtButton from '@/Reusable/HtButton.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { PageName } from '@/utils/pages';
import { route } from '@/utils/route';
import { faArrowRightFromBracket, faCaretDown, faCaretUp, faCompass, faUser } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { Link, usePage } from '@inertiajs/vue3';
import { Tippy } from 'vue-tippy';

const { user, loading } = useUserInfo();
const languageParams = useLanguageParams();
const page = usePage();
</script>

<template>
    <div class="user-menu">
        <Tippy :interactive="true" trigger="click" :arrow="false">
            <template #default="{ state }">
                <HtButton
                    :color="user ? 'primary' : undefined"
                    :icon-start="user ? faUser : faCompass"
                    :icon-end="state.isVisible ? faCaretDown : faCaretUp"
                    :pressed="state.isVisible"
                >
                    {{ user ? user.name : $t('global.nav.menu') }}
                </HtButton>
            </template>
            <template #content="{ hide }">
                <nav class="nav">
                    <Link
                        :href="route(PageName.Home, languageParams())"
                        :class="['nav-link', { current: page.component === 'Picker' }]"
                        @click.passive="hide"
                    >
                        <PageIcon :page="PageName.Home" :fixed-width="true" />
                        <span>{{ $t('actions.home') }}</span>
                    </Link>
                    <hr class="nav-divider" />
                    <Link
                        :href="route('bot_info.show', languageParams())"
                        :class="['nav-link', { current: page.component === 'BotInfo/IndexComponent' }]"
                        @click.passive="hide"
                    >
                        <PageIcon :page="PageName.BotInfo" :fixed-width="true" />
                        <span>{{ $t('botInfo.heading') }}</span>
                    </Link>
                    <Link
                        :href="route('api_info.show', languageParams())"
                        :class="['nav-link', { current: page.component === 'Api/IndexComponent' }]"
                        @click.passive="hide"
                    >
                        <PageIcon :page="PageName.Api" :fixed-width="true" />
                        <span>{{ $t('global.nav.api') }}</span>
                    </Link>
                    <Link
                        :href="route('analytics.show', languageParams())"
                        :class="['nav-link', { current: page.component === 'Analytics/IndexComponent' }]"
                        @click.passive="hide"
                    >
                        <PageIcon :page="PageName.Analytics" :fixed-width="true" />
                        <span>{{ $t('global.nav.analytics') }}</span>
                    </Link>
                    <template v-if="user">
                        <hr class="nav-divider" />
                        <Link
                            :href="route('settings.edit', languageParams())"
                            :class="['nav-link', { current: page.component === 'Settings/IndexComponent' }]"
                            @click.passive="hide"
                        >
                            <PageIcon :page="PageName.Settings" :fixed-width="true" />
                            <span>{{ $t('global.nav.botSettings') }}</span>
                        </Link>
                        <Link
                            :href="route('profile.edit', languageParams())"
                            :class="['nav-link', { current: page.component === 'Profile/IndexComponent' }]"
                            @click.passive="hide"
                        >
                            <PageIcon :page="PageName.Profile" :fixed-width="true" />
                            <span>{{ $t('global.nav.profile') }}</span>
                        </Link>
                        <Link
                            :href="route('auth.logout')"
                            method="post"
                            as="button"
                            class="nav-link"
                            @click.passive="hide"
                        >
                            <FontAwesomeIcon :icon="faArrowRightFromBracket" :fixed-width="true" />
                            <span>{{ $t('actions.log_out') }}</span>
                        </Link>
                    </template>
                </nav>
            </template>
        </Tippy>
        <HtLinkButton
            v-if="!user"
            color="primary"
            :href="route('auth.redirect', { provider: 'discord' })"
            :external="true"
            :target-blank="false"
            :loading="loading"
        >
            {{ $t('actions.log_in') }}
        </HtLinkButton>
    </div>
</template>
