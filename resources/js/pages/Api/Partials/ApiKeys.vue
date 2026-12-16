<script setup lang="ts">
import { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import { isApiKeyExpired } from '@/utils/api-keys';
import { route } from '@/utils/route';
import HtAccordion from '@/Reusable/HtAccordion.vue';
import HtAccordionItem from '@/Reusable/HtAccordionItem.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtBadge from '@/Reusable/HtBadge.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCopyableText from '@/Reusable/HtCopyableText.vue';
import HtFormCheckboxControlled from '@/Reusable/HtFormCheckboxControlled.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormControlGroup from '@/Reusable/HtFormControlGroup.vue';
import HtFormSelect from '@/Reusable/HtFormSelect.vue';
import HtFormSubmitButton from '@/Reusable/HtFormSubmitButton.vue';
import HtInput from '@/Reusable/HtInput.vue';
import { faArrowsRotate, faPlus, faTimes, faTrash } from '@fortawesome/free-solid-svg-icons';
import { FontAwesomeIcon } from '@fortawesome/vue-fontawesome';
import { router, useForm, useHttp } from '@inertiajs/vue3';
import { computed, nextTick, ref, useTemplateRef, watch } from 'vue';

export interface ApiKeyInfo {
    id: string;
    name: string;
    discordUserId: string;
    scopes: string[];
    createdAt: string;
    lastUsedAt: string | null;
    expiresAt: string | null;
}

interface NewApiKey {
    id: string;
    name: string;
    token: string;
}

/**
 * Must match StoreApiKeyRequest::EXPIRY_DAYS
 */
const EXPIRY_DAYS = [30, 90, 365];

const props = defineProps<{
    apiKeys: ApiKeyInfo[];
    scopes: string[];
    discordUsers: DiscordUserInfoProps[];
}>();

// Comes back in the response to our own request and lives only here: in flash data or a prop it could be rendered into another page
const newKey = ref<NewApiKey | null>(null);

const newKeyAlert = useTemplateRef<HTMLElement>('new-key-alert');

const CREATE_ID = 'create';
const keyItemId = (id: string) => `key-${id}`;

// With no keys yet the only thing to do here is to create one
const openItems = ref<string[]>(props.apiKeys.length === 0 ? [CREATE_ID] : []);

// The key is shown above the list, and the page keeps its scroll position, so bring it into view. The new key's item opens
// in place of the form, as that is the one the visitor was looking at.
watch(newKey, async (value) => {
    if (!value) {
        return;
    }
    openItems.value = [keyItemId(value.id)];
    await nextTick();
    newKeyAlert.value?.scrollIntoView({ block: 'center', behavior: 'smooth' });
});

const showNewKey = (key: NewApiKey) => {
    newKey.value = key;
    router.reload({ only: ['apiKeys'] });
};

const form = useHttp<
    {
        name: string;
        discord_user_id: string;
        scopes: string[];
        expires_in_days: number | null;
    },
    NewApiKey
>({
    name: '',
    discord_user_id: props.discordUsers[0]?.id ?? '',
    scopes: ['timestamps:create'],
    expires_in_days: 90,
});

const submit = () => {
    form.post(route('api_keys.store'), {
        onSuccess: (key) => {
            form.reset('name');
            showNewKey(key);
        },
        // Validation errors end up in the form and server errors in a toast
    }).catch(() => undefined);
};

const handleScopeChange = (e: Event) => {
    const target = e.target;
    if (!(target instanceof HTMLInputElement)) {
        return;
    }

    form.scopes = target.checked
        ? [...form.scopes, target.value]
        : form.scopes.filter((scope) => scope !== target.value);
};
const discordUsersIndex = computed(() =>
    props.discordUsers.reduce(
        (a, c) => ({ ...a, [c.id]: c }),
        {} as Record<DiscordUserInfoProps['id'], DiscordUserInfoProps>,
    ),
);
const accountName = (discordUserId: string) => discordUsersIndex.value[discordUserId]?.name ?? discordUserId;

// A plain UTC date, so what the server rendered is exactly what the browser shows
const formatDate = (iso: string) => iso.slice(0, 10);

const isExpired = (key: ApiKeyInfo) => isApiKeyExpired(key);

const rotateForm = useHttp<Record<string, never>, NewApiKey>({});
const revokeForm = useForm({});
const confirming = ref<{ id: string; action: 'rotate' | 'revoke' } | null>(null);

const runAction = (key: ApiKeyInfo, action: 'rotate' | 'revoke') => {
    const onFinish = () => {
        confirming.value = null;
    };
    if (action === 'rotate') {
        rotateForm
            .post(route('api_keys.rotate', { token_id: key.id }), { onSuccess: showNewKey, onFinish })
            .catch(() => undefined);
    } else {
        revokeForm.delete(route('api_keys.destroy', { token_id: key.id }), { preserveScroll: true, onFinish });
    }
};

const canCreate = computed(() => props.discordUsers.length > 0);
</script>

<template>
    <HtCard>
        <template #header>
            <h2>{{ $t('profile.apiKeys.heading') }}</h2>
        </template>

        <p class="mt-1 mb-3">
            {{ $t('profile.apiKeys.description') }}
        </p>

        <div v-if="newKey" ref="new-key-alert">
            <HtAlert type="warning" :closable="false" class="mb-3">
                <template #title>
                    {{ $t('profile.apiKeys.newKey.heading', { name: newKey.name }) }}
                </template>
                <template #text>
                    <p class="mb-2">
                        {{ $t('profile.apiKeys.newKey.warning') }}
                    </p>
                    <HtCopyableText :data="newKey.token" />
                </template>
            </HtAlert>
        </div>

        <p v-if="apiKeys.length === 0" class="mb-3">
            {{ $t('profile.apiKeys.none') }}
        </p>

        <HtAccordion v-model:open="openItems" class="api-keys">
            <HtAccordionItem v-for="key of apiKeys" :id="keyItemId(key.id)" :key="key.id">
                <template #header>
                    <strong class="api-key-name">{{ key.name }}</strong>
                    <HtBadge v-for="scope of key.scopes" :key="scope" class="ms-1">
                        <code>{{ scope }}</code>
                    </HtBadge>
                    <HtBadge v-if="isExpired(key)" color="danger" class="ms-1">
                        {{ $t('profile.apiKeys.list.expired') }}
                    </HtBadge>
                </template>

                <div>
                    <ul>
                        <li>
                            {{ $t('profile.apiKeys.list.actsAs', { accountName: accountName(key.discordUserId) }) }}
                        </li>
                        <li>{{ $t('profile.apiKeys.list.createdAt', { createdAt: formatDate(key.createdAt) }) }}</li>
                        <li>
                            {{
                                $t('profile.apiKeys.list.lastUsedAt', {
                                    lastUsedAt: key.lastUsedAt
                                        ? formatDate(key.lastUsedAt)
                                        : $t('profile.apiKeys.list.neverUsed'),
                                })
                            }}
                        </li>
                        <li v-if="key.expiresAt">
                            {{ $t('profile.apiKeys.list.expiresAt', { expiresAt: formatDate(key.expiresAt) }) }}
                        </li>
                    </ul>
                </div>
                <div>
                    <template v-if="confirming?.id !== key.id">
                        <HtButton
                            class="me-3"
                            color="warning"
                            :icon-start="faArrowsRotate"
                            @click="confirming = { id: key.id, action: 'rotate' }"
                        >
                            {{ $t('profile.apiKeys.list.rotate') }}
                        </HtButton>
                        <HtButton
                            color="danger"
                            :icon-start="faTrash"
                            @click="confirming = { id: key.id, action: 'revoke' }"
                        >
                            {{ $t('profile.apiKeys.list.revoke') }}
                        </HtButton>
                    </template>
                    <template v-else>
                        <p class="mb-2">
                            {{ $t(`profile.apiKeys.list.${confirming.action}Confirm`, { name: key.name }) }}
                        </p>
                        <HtButton class="me-3" :icon-start="faTimes" @click="confirming = null">
                            {{ $t('actions.cancel') }}
                        </HtButton>
                        <HtButton
                            v-if="confirming?.action"
                            :color="confirming?.action === 'revoke' ? 'danger' : 'warning'"
                            :disabled="rotateForm.processing || revokeForm.processing"
                            :aria-busy="rotateForm.processing || revokeForm.processing ? 'true' : undefined"
                            :icon-start="confirming?.action === 'revoke' ? faTrash : faArrowsRotate"
                            @click="runAction(key, confirming?.action)"
                        >
                            {{ $t('actions.confirm') }}
                        </HtButton>
                    </template>
                </div>
            </HtAccordionItem>

            <HtAccordionItem v-if="canCreate" :id="CREATE_ID">
                <template #header>
                    <FontAwesomeIcon :icon="faPlus" class="me-2" />
                    {{ $t('profile.apiKeys.create.heading') }}
                </template>

                <form @submit.prevent="submit">
                    <HtFormControlGroup :vertical="true">
                        <HtFormControl id="api-key-name" :label="$t('profile.apiKeys.create.name')">
                            <HtInput
                                v-model="form.name"
                                type="text"
                                class="mt-1"
                                required
                                maxlength="64"
                                autocomplete="off"
                                :placeholder="$t('profile.apiKeys.create.namePlaceholder')"
                            />
                            <template #message>
                                <FormMessage type="error" class="mt-2" :message="form.errors.name" />
                            </template>
                        </HtFormControl>

                        <HtFormControl id="api-key-account" :label="$t('profile.apiKeys.create.account')">
                            <HtFormSelect
                                v-model="form.discord_user_id"
                                name="discord_user_id"
                                :disabled="discordUsers.length < 2"
                            >
                                <option v-for="user of discordUsers" :key="user.id" :value="user.id">
                                    {{ user.name }}
                                </option>
                            </HtFormSelect>
                            <template #message>
                                <FormMessage type="error" class="mt-2" :message="form.errors.discord_user_id" />
                            </template>
                        </HtFormControl>

                        <HtFormControl id="api-key-scopes" :label="$t('profile.apiKeys.create.scopes')">
                            <template #message>
                                <FormMessage
                                    type="error"
                                    class="mt-2"
                                    :message="form.errors.scopes ?? form.errors['scopes.0']"
                                />
                            </template>
                        </HtFormControl>
                        <HtFormCheckboxControlled
                            v-for="scope of scopes"
                            :id="`api-key-scope-${scope}`"
                            :key="scope"
                            :checked="form.scopes.includes(scope)"
                            name="scopes[]"
                            :value="scope"
                            @change="handleScopeChange"
                        >
                            <template #label>
                                {{ $t(`profile.apiKeys.scopes.${scope}`) }}
                                <HtBadge class="ms-1">
                                    <code>{{ scope }}</code>
                                </HtBadge>
                            </template>
                        </HtFormCheckboxControlled>

                        <HtFormControl id="api-key-expiry" :label="$t('profile.apiKeys.create.expiry')">
                            <HtFormSelect v-model="form.expires_in_days" name="expires_in_days">
                                <option v-for="days of EXPIRY_DAYS" :key="days" :value="days">
                                    {{ $tChoice('profile.apiKeys.create.expiresInDays', days) }}
                                </option>
                                <option :value="null">
                                    {{ $t('profile.apiKeys.create.neverExpires') }}
                                </option>
                            </HtFormSelect>
                            <template #message>
                                <FormMessage type="error" class="mt-2" :message="form.errors.expires_in_days" />
                            </template>
                        </HtFormControl>
                    </HtFormControlGroup>

                    <HtFormSubmitButton
                        id="create-api-key"
                        :form="form"
                        :save-text="$t('profile.apiKeys.create.submit')"
                        :success-text="$t('profile.apiKeys.create.submit')"
                    />
                </form>
            </HtAccordionItem>
        </HtAccordion>
    </HtCard>
</template>
