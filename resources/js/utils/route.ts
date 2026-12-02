import { usePage } from '@inertiajs/vue3';
import { createRoute } from '@went.tf/laravel-rust-ziggy';
import routes from '@/ziggy/routes.json';

/**
 * Builds a URL from a route's name: `route('static_pages.legal', { language: 'de' })` is `/de/legal`. The names, URIs and
 * parameters come from the application's route table (`UPDATE_ZIGGY=1 cargo test --test ziggy` regenerates them), and
 * `appUrl` is what an absolute URL starts with.
 */
export const route = createRoute(() => ({ url: usePage().props.appUrl, routes: routes.routes }));
