<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCardForms from '@/Reusable/HtCardForms.vue';
import { computed } from 'vue';
import TranslationCreditOverrideEntry from './TranslationCreditOverrideEntry.vue';

const props = defineProps<{
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
}>();

const allTranslators = computed(() => props.crowdinUsers.flatMap((user) => user.translators ?? []));
</script>

<template>
    <HtCard v-if="allTranslators.length > 0">
        <template #header>
            <h2>{{ $t('profile.creditOverrides.heading') }}</h2>

            <p class="mt-1">
                {{ $t('profile.creditOverrides.description') }}
            </p>

            <HtAlert type="warning" :closable="false" class="mt-3">
                <template #text>
                    {{ $t('profile.creditOverrides.reApprovalWarning') }}
                </template>
            </HtAlert>
        </template>

        <HtCardForms>
            <TranslationCreditOverrideEntry
                v-for="translator in allTranslators"
                :key="translator.id"
                :translator="translator"
                :all-translators="allTranslators"
                :crowdin-users="crowdinUsers"
                :discord-users="discordUsers"
            />
        </HtCardForms>
    </HtCard>
</template>
