<script setup lang="ts">
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { dateTimeLibraryInject } from '@/injection-keys';
import { MessageTimestampFormat } from '@/model/message-timestamp-format';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { GITHUB_REPO_URL } from '@/utils/app';
import { computed, inject } from 'vue';
import { Tippy } from 'vue-tippy';

const commitHash = __GIT_COMMIT_HASH__;
const commitDate = __GIT_COMMIT_DATE__;

const dtl = inject(dateTimeLibraryInject);

const commitUrl = computed(() => (commitHash ? `${GITHUB_REPO_URL}/commit/${commitHash}` : null));

const commitTs = computed(() => (commitDate && dtl?.value ? dtl.value.fromIsoString(commitDate) : undefined));
</script>

<template>
    <Tippy v-if="commitHash && commitUrl" class="build-info">
        <!-- The page cache only stores a page whose server render says it is of the same build as the app -->
        <HtExternalLink :href="commitUrl" :data-ssr-build="commitHash">
            {{ commitHash }}
        </HtExternalLink>
        <template v-if="commitTs" #content>
            <!-- The relative time is rendered at request time (and may come from the page cache), so it differs from the client's by hydration -->
            <span data-allow-mismatch="text">
                <TimestampPreview :ts="commitTs" :format="MessageTimestampFormat.RELATIVE" />
            </span>
        </template>
    </Tippy>
</template>
