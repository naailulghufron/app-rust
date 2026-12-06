import { router, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import type { DockAction, DockMenuItem, DrawerTab, SharedProps } from '../types';

/**
 * The standard record actions every document gets: Print & share, Files & comments, and More
 * (favorites, activity log, copy link), plus the drawer they open.
 */
export function useRecordActions(title: () => string) {
    const page = usePage<SharedProps>();
    const drawer = ref<DrawerTab | null>(null);

    const path = computed(() => page.url.split('?')[0]);
    const favorite = computed(() => page.props.favorites?.find((entry) => entry.url === path.value));

    function share(channel: 'email' | 'whatsapp') {
        const url = window.location.href;
        const text = `${title()} — ${url}`;
        window.open(
            channel === 'email'
                ? `mailto:?subject=${encodeURIComponent(title())}&body=${encodeURIComponent(text)}`
                : `https://wa.me/?text=${encodeURIComponent(text)}`,
            '_blank',
            'noopener',
        );
    }

    const toggleFavorite = () =>
        router.post('/favorites', { url: path.value, title: title() }, { preserveScroll: true, preserveState: true });

    const actions = (more: DockMenuItem[] = []): DockAction[] => [
        {
            key: 'share',
            label: 'Print & share',
            icon: 'print',
            group: 'record',
            shortcut: 'mod+p',
            menu: [
                { label: 'Print this page', onClick: () => window.print() },
                { label: 'Send by email', onClick: () => share('email') },
                { label: 'Send by WhatsApp', onClick: () => share('whatsapp') },
            ],
        },
        {
            key: 'files',
            label: 'Files & comments',
            icon: 'attach',
            group: 'record',
            menu: [
                { label: 'Attachments', onClick: () => (drawer.value = 'files') },
                { label: 'Comments', onClick: () => (drawer.value = 'comments') },
            ],
        },
        {
            key: 'more',
            label: 'More',
            icon: 'more',
            group: 'record',
            badge: Boolean(favorite.value),
            menu: [
                { label: favorite.value ? 'Remove from favorites' : 'Add to favorites', onClick: toggleFavorite },
                { label: 'Activity log', onClick: () => (drawer.value = 'history') },
                { label: 'Copy link', onClick: () => navigator.clipboard.writeText(window.location.href) },
                ...more,
            ],
        },
    ];

    return { drawer, actions, favorite };
}
