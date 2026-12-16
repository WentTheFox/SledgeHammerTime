<script setup lang="ts">
import FormMessage from '@/Components/FormMessage.vue';
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { dateTimeLibraryInject } from '@/injection-keys';
import { type MessageTimestampFormat, validMessageTimestampFormats } from '@/model/message-timestamp-format';
import HtBadge from '@/Reusable/HtBadge.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtFormCheckboxControlled from '@/Reusable/HtFormCheckboxControlled.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormControlGroup from '@/Reusable/HtFormControlGroup.vue';
import HtFormSubmitButton from '@/Reusable/HtFormSubmitButton.vue';
import HtInput from '@/Reusable/HtInput.vue';
import { route } from '@/utils/route';
import { useForm, usePage } from '@inertiajs/vue3';
import { computed, inject, nextTick, onMounted, useTemplateRef } from 'vue';

const user = usePage().props.auth?.user;
const dtl = inject(dateTimeLibraryInject);

const form = useForm({
    name: user?.name ?? '',
    hidden_formats: (user?.hiddenFormats ?? []) as string[],
});

// The input is disabled until hydration, which is too late for the autofocus attribute
const nameInput = useTemplateRef<InstanceType<typeof HtInput>>('name-input');
onMounted(() => nextTick(() => nameInput.value?.focus()));

const now = computed(() => dtl?.value.now());
const formats = [...validMessageTimestampFormats] as MessageTimestampFormat[];

const handleHiddenChange = (e: Event) => {
    const target = e.target;
    if (!(target instanceof HTMLInputElement)) {
        return;
    }

    form.hidden_formats = target.checked
        ? [...form.hidden_formats, target.value]
        : form.hidden_formats.filter((value) => value !== target.value);
};
</script>

<template>
    <HtCard>
        <template #header>
            <h2>{{ $t('profile.information.heading') }}</h2>

            <p class="mt-1">
                {{ $t('profile.information.description') }}
            </p>
        </template>

        <template #default>
            <form @submit.prevent="form.patch(route('profile.update'))">
                <HtFormControlGroup :vertical="true">
                    <HtFormControl id="name" :label="$t('profile.information.displayName')">
                        <HtInput
                            id="name"
                            ref="name-input"
                            v-model="form.name"
                            type="text"
                            class="mt-1"
                            required
                            autocomplete="name"
                        />
                        <template #message>
                            <FormMessage type="error" class="mt-2" :message="form.errors.name" />
                        </template>
                    </HtFormControl>
                    <HtFormControl id="hidden-formats" :label="$t('profile.information.hiddenFormats')">
                        <template #message>
                            <FormMessage type="error" class="mt-2" :message="form.errors.hidden_formats" />
                        </template>
                    </HtFormControl>
                    <HtFormCheckboxControlled
                        v-for="format in formats"
                        :id="'hide-' + format"
                        :key="format"
                        :checked="form.hidden_formats.includes(format)"
                        name="hidden_formats[]"
                        :value="format"
                        @change="handleHiddenChange"
                    >
                        <template #label>
                            {{ format }}
                            <HtBadge class="ms-1">
                                <TimestampPreview v-if="now" :ts="now" :format="format" />
                            </HtBadge>
                        </template>
                    </HtFormCheckboxControlled>
                </HtFormControlGroup>

                <HtFormSubmitButton
                    id="update-profile"
                    :form="form"
                    :success-text="$t('profile.information.saveSuccess')"
                />
            </form>
        </template>
    </HtCard>
</template>
