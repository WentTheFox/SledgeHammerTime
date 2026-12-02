import { rangeLimitInput } from '@/utils/time';
import { ModelRef, Ref } from 'vue';

export const inputRangeLimitBlurHandlerFactory =
    (targetRef: Ref<number> | ModelRef<number>) =>
    (e: FocusEvent): void => {
        const limitedValue = rangeLimitInput(e.target);
        if (limitedValue === targetRef.value) return;

        targetRef.value = limitedValue;
    };
