<script setup lang="ts">
import ApplicationLogo from '@/Components/ApplicationLogo.vue';
import DesignAlerts from '@/pages/Design/Elements/DesignAlerts.vue';
import DesignBadges from '@/pages/Design/Elements/DesignBadges.vue';
import DesignBotInfo from '@/pages/Design/Elements/DesignBotInfo.vue';
import DesignButtons from '@/pages/Design/Elements/DesignButtons.vue';
import DesignCollapsible from '@/pages/Design/Elements/DesignCollapsible.vue';
import DesignForms from '@/pages/Design/Elements/DesignForms.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import HtTable from '@/Reusable/HtTable.vue';
import { createSeededRandom } from '@/utils/app';
import { loremIpsum } from 'lorem-ipsum';

const placeholderText = loremIpsum({ random: createSeededRandom(1) });
</script>

<template>
    <HtCard>
        <template #header>
            <h2>HammerTimeCSS</h2>
        </template>
        <p>
            These elements are styled by the shared design system, which is published separately as
            <HtExternalLink href="https://wentthefox.github.io/HammerTimeCSS/"> HammerTimeCSS </HtExternalLink>.
        </p>
    </HtCard>

    <DesignAlerts :placeholder-text="placeholderText" />

    <HtCard>
        <template #header>
            <h2>Logo</h2>
        </template>

        <ApplicationLogo :size="100" />
    </HtCard>

    <HtCard>
        <template #header>
            <h2>Buttons</h2>
        </template>
        <DesignButtons />
    </HtCard>

    <DesignForms />

    <HtCard>
        <template #header>
            <h2>Badges</h2>
        </template>
        <div>
            <DesignBadges />
            <div>&nbsp;</div>
            <DesignBadges prefix="Prefixed" />
            <div>&nbsp;</div>
            <DesignBadges suffix="Suffixed" />
            <div>&nbsp;</div>
            <DesignBadges prefix="Prefixed" suffix="Suffixed" />
        </div>
    </HtCard>

    <HtCard>
        <template #header>
            <h2>Table</h2>
        </template>

        <HtTable>
            <thead>
                <tr>
                    <th>Table Header Cell 1</th>
                    <th>Table Header Cell 2</th>
                    <th>Table Header Cell 3</th>
                </tr>
            </thead>
            <tbody>
                <tr>
                    <td>Table Body Data Cell 1 / 1</td>
                    <td>Table Body Data Cell 1 / 2</td>
                    <td>Table Body Data Cell 1 / 3</td>
                </tr>
                <tr>
                    <th>Table Body header Cell 2 / 1</th>
                    <td>Table Body Data Cell 2 / 2</td>
                    <td>Table Body Data Cell 2 / 3</td>
                </tr>
            </tbody>
            <tfoot>
                <tr>
                    <td>Table Footer Cell 1</td>
                    <td>Table Footer Cell 2</td>
                    <td>Table Footer Cell 3</td>
                </tr>
            </tfoot>
        </HtTable>
    </HtCard>

    <HtCard>
        <template #header>
            <h2>Collapsible</h2>
        </template>

        <DesignCollapsible />
    </HtCard>
    <DesignBotInfo />
</template>
