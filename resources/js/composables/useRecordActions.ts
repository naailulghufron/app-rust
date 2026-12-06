import { ref } from 'vue';

import type { DockAction, DrawerTab } from '../types';

/** The standard Share / Files / History dock actions for any record, plus the drawer state they open. */
export function useRecordActions(title: () => string) {
    const drawer = ref<DrawerTab | null>(null);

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

    const actions = (): DockAction[] => [
        {
            key: 'share',
            label: 'Print & share',
            icon: 'print',
            group: 'record',
            shortcut: 'mod+p',
            menu: [
                { label: 'Print this page', onClick: () => window.print() },
                { label: 'Copy link', onClick: () => navigator.clipboard.writeText(window.location.href) },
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
            key: 'history',
            label: 'History',
            icon: 'history',
            group: 'record',
            onClick: () => (drawer.value = 'history'),
        },
    ];

    return { drawer, actions };
}
