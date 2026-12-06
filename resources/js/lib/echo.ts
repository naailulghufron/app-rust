import Echo from 'laravel-echo';
import Pusher from 'pusher-js';

let instance: Echo<'reverb'> | null = null;

/** One shared Reverb connection, or none when the server isn't configured for this build. */
export function echo(): Echo<'reverb'> | null {
    if (instance || typeof window === 'undefined' || !import.meta.env.VITE_REVERB_APP_KEY) return instance;

    const tls = import.meta.env.VITE_REVERB_SCHEME === 'https';
    instance = new Echo({
        broadcaster: 'reverb',
        Pusher,
        key: import.meta.env.VITE_REVERB_APP_KEY,
        wsHost: import.meta.env.VITE_REVERB_HOST,
        wsPort: Number(import.meta.env.VITE_REVERB_PORT ?? 80),
        wssPort: Number(import.meta.env.VITE_REVERB_PORT ?? 443),
        forceTLS: tls,
        enabledTransports: ['ws', 'wss'],
        namespace: false,
    });
    return instance;
}
