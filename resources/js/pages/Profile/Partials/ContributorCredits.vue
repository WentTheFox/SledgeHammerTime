<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCardForms from '@/Reusable/HtCardForms.vue';
import type { ContributorCredit } from '@/model/contributor-credit';
import ContributorCreditEntry from './ContributorCreditEntry.vue';

defineProps<{
    credits: ContributorCredit[];
    crowdinUsers: CrowdinUserInfoProps[];
    discordUsers: DiscordUserInfoProps[];
}>();
</script>

<template>
    <HtCard v-if="credits.length > 0" data-testid="contributor-credit-settings">
        <template #header>
            <h2>{{ $t('profile.contributorCredits.heading') }}</h2>

            <p class="mt-1">
                {{ $t('profile.contributorCredits.description') }}
            </p>

            <HtAlert type="warning" :closable="false" class="mt-3">
                <template #text>
                    {{ $t('profile.creditOverrides.reApprovalWarning') }}
                </template>
            </HtAlert>
        </template>

        <HtCardForms>
            <ContributorCreditEntry
                v-for="credit in credits"
                :key="credit.id"
                :credit="credit"
                :crowdin-users="crowdinUsers"
                :discord-users="discordUsers"
            />
        </HtCardForms>
    </HtCard>
</template>
