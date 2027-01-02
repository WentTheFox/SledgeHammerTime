import { route } from '@/utils/route';
import type { User } from '@/types';
import { usePage } from '@inertiajs/vue3';
import { onMounted, ref, watch } from 'vue';

/**
 * The logged-in person. The pages the cache serves to everyone carry no user, so those fetch it once they are on screen.
 */
export const useUserInfo = () => {
    const page = usePage();
    const user = ref<User | null>(page.props.auth?.user ?? null);
    const loading = ref(false);

    watch(
        () => page.props.auth?.user,
        (next) => {
            if (next) {
                user.value = next;
            }
        },
    );

    onMounted(async () => {
        if (user.value) {
            return;
        }

        loading.value = true;
        try {
            const response = await fetch(route('frontend.user_info'), { headers: { accept: 'application/json' } });
            if (response.ok) {
                user.value = (await response.json()) as User | null;
            }
        } finally {
            loading.value = false;
        }
    });

    return { user, loading };
};
