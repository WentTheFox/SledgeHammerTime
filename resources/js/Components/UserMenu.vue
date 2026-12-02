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
import { Link } from '@inertiajs/vue3';
import { Tippy } from 'vue-tippy';

const { user, loading } = useUserInfo();
const languageParams = useLanguageParams();
</script>

<template>
    <div class="user-menu">
        <Tippy v-if="user" :interactive="true" trigger="click" :arrow="false">
            <template #default="{ state }">
                <HtButton
                    color="primary"
                    :icon-start="faUser"
                    :icon-end="state.isVisible ? faCaretDown : faCaretUp"
                    :pressed="state.isVisible"
                >
                    {{ user.name }}
                </HtButton>
            </template>
            <template #content="{ hide }">
                <nav class="nav">
                    <Link :href="route('settings.edit', languageParams())" class="nav-link" @click.passive="hide">
                        <PageIcon :page="PageName.Settings" :fixed-width="true" />
                        <span>{{ $t('global.nav.botSettings') }}</span>
                    </Link>
                    <Link :href="route('profile.edit', languageParams())" class="nav-link" @click.passive="hide">
                        <PageIcon :page="PageName.Profile" :fixed-width="true" />
                        <span>{{ $t('global.nav.profile') }}</span>
                    </Link>
                    <Link :href="route('auth.logout')" method="post" as="button" class="nav-link" @click.passive="hide">
                        <FontAwesomeIcon :icon="faArrowRightFromBracket" :fixed-width="true" />
                        <span>{{ $t('actions.log_out') }}</span>
                    </Link>
                </nav>
            </template>
        </Tippy>
        <HtLinkButton
            v-else
            color="primary"
            :icon-start="faCompass"
            :href="route('auth.redirect', { provider: 'discord' })"
            :external="true"
            :target-blank="false"
            :loading="loading"
        >
            {{ $t('actions.log_in') }}
        </HtLinkButton>
    </div>
</template>
