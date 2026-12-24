import { config as fontAwesomeConfig } from '@fortawesome/fontawesome-svg-core';
import { showRequestFailedToast } from '@/composables/useToasts';
import { requestJson, setRequestFailureListener } from '@/utils/http';
import { getFailedRequestTraceId } from '@/utils/request-failed-toast';

window.requestJson = requestJson;

// A failed request shows the trace id the server sent with it, which a user can report
setRequestFailureListener((error) => {
  const headers = error.response && Object.fromEntries(error.response.headers);
  const traceId = getFailedRequestTraceId(error.status, headers);
  if (traceId) {
    showRequestFailedToast(traceId);
  }
});

fontAwesomeConfig.autoAddCss = false;

/**
 * Echo exposes an expressive API for subscribing to channels and listening
 * for events that are broadcast by Laravel. Echo and event broadcasting
 * allows your team to easily build robust real-time web applications.
 */

// import Echo from 'laravel-echo';

// import Pusher from 'pusher-js';
// window.Pusher = Pusher;

// window.Echo = new Echo({
//     broadcaster: 'pusher',
//     key: import.meta.env.VITE_PUSHER_APP_KEY,
//     cluster: import.meta.env.VITE_PUSHER_APP_CLUSTER ?? 'mt1',
//     wsHost: import.meta.env.VITE_PUSHER_HOST ? import.meta.env.VITE_PUSHER_HOST : `ws-${import.meta.env.VITE_PUSHER_APP_CLUSTER}.pusher.com`,
//     wsPort: import.meta.env.VITE_PUSHER_PORT ?? 80,
//     wssPort: import.meta.env.VITE_PUSHER_PORT ?? 443,
//     forceTLS: (import.meta.env.VITE_PUSHER_SCHEME ?? 'https') === 'https',
//     enabledTransports: ['ws', 'wss'],
// });
