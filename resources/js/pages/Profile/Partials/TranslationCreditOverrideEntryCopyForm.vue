<script setup lang="ts">
import type { Translator } from '@/Components/CrowdinUserInfo.vue';
import FormMessage from '@/Components/FormMessage.vue';
import HtFormCombobox from '@/Reusable/HtFormCombobox.vue';
import HtFormControl from '@/Reusable/HtFormControl.vue';
import HtFormControlGroup from '@/Reusable/HtFormControlGroup.vue';
import HtFormSubmitButton from '@/Reusable/HtFormSubmitButton.vue';
import type { ComboboxOption } from '@/utils/combobox';
import { LANGUAGES, type AvailableLanguage } from '@/utils/language-settings';
import { route } from '@/utils/route';
import { faCopy, faLanguage } from '@fortawesome/free-solid-svg-icons';
import { useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import LanguageCodeAddon from './LanguageCodeAddon.vue';

const props = defineProps<{
    translator: Translator;
    allTranslators: Translator[];
    ownerCrowdinUserId: string | null;
}>();

const copyForm = useForm({ sourceLanguage: null as string | null });
copyForm.transform((data) => ({ source_language: data.sourceLanguage }));

const options = computed(() =>
    props.allTranslators
        .filter((translator) => translator.languageCode !== props.translator.languageCode)
        .map((translator): ComboboxOption => ({
            label: LANGUAGES[translator.languageCode as AvailableLanguage]?.nativeName ?? translator.languageCode,
            value: translator.languageCode,
        })),
);

const submit = () => {
    copyForm.put(
        route('credit_overrides.copy', {
            crowdin_user: props.ownerCrowdinUserId ?? '',
            language_code: props.translator.languageCode,
        }),
        { preserveScroll: true, preserveState: false },
    );
};
</script>

<template>
    <form @submit.prevent="submit">
        <HtFormControlGroup :vertical="true">
            <HtFormControl
                :id="`source-language-${translator.languageCode}`"
                :label="$t('profile.creditOverrides.creditSourceLanguage')"
                :label-icon="faLanguage"
                :has-combobox="true"
            >
                <HtFormCombobox
                    v-model="copyForm.sourceLanguage"
                    :options="options"
                    :addon-component="LanguageCodeAddon"
                    :allow-typing="false"
                />
                <template #message>
                    <FormMessage
                        type="error"
                        class="mt-2"
                        :message="(copyForm.errors as Record<string, string | undefined>).source_language"
                    />
                </template>
            </HtFormControl>
        </HtFormControlGroup>

        <HtFormSubmitButton
            :id="`submit-copy-${translator.id}`"
            type="submit"
            color="primary"
            :loading="copyForm.processing"
            :disabled="!copyForm.sourceLanguage"
            :save-icon="faCopy"
            :success-text="$t('profile.creditOverrides.copySuccess')"
            :form="copyForm"
        />
    </form>
</template>
