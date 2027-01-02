<script setup lang="ts">
import HtButtonContent, { HtButtonContentProps } from '@/Reusable/HtButtonContent.vue';
import { ButtonColors, ButtonSizes, getButtonClasses } from '@/utils/buttons';
import type { Method } from '@inertiajs/core';
import { Link } from '@inertiajs/vue3';
import { computed } from 'vue';

interface CommonLinkButtonProps {
    /**
     * Defaults to gray when not provided
     */
    color?: ButtonColors;
    class?: string | Record<string, boolean>;
    href: string;
    block?: boolean;
    pressed?: boolean;
    size?: ButtonSizes;
}

type ConditionalLinkButtonProps =
    | {
          external?: false;
          method?: Method;
          as?: 'button';
          /**
           * Replace the current history entry instead of adding a new one
           */
          replace?: boolean;
          targetBlank?: undefined;
      }
    | {
          // eslint-disable-next-line -- Conditional type confuses the rule
          external: true;
          as?: undefined;
          method?: undefined;
          replace?: undefined;
          targetBlank?: boolean;
      };

const props = withDefaults(
    defineProps<CommonLinkButtonProps & ConditionalLinkButtonProps & Partial<HtButtonContentProps>>(),
    {
        color: undefined,
        class: undefined,
        loading: false,
        block: false,
        as: undefined,
        pressed: false,
        iconOnly: false,
        iconStart: undefined,
        iconEnd: undefined,
        external: false,
        method: undefined,
        replace: false,
        targetBlank: undefined,
        size: undefined,
    },
);

const buttonClasses = computed(() => getButtonClasses(props));
</script>

<template>
    <a
        v-if="external"
        :class="buttonClasses"
        :href="href"
        :target="!targetBlank ? undefined : '_blank'"
        rel="noreferrer noopener"
    >
        <HtButtonContent :loading="loading" :icon-only="iconOnly" :icon-start="iconStart" :icon-end="iconEnd">
            <slot />
        </HtButtonContent>
    </a>
    <Link v-else :class="buttonClasses" :href="href" :method="method" :as="as" :replace="replace">
        <HtButtonContent :loading="loading" :icon-only="iconOnly" :icon-start="iconStart" :icon-end="iconEnd">
            <slot />
        </HtButtonContent>
    </Link>
</template>
