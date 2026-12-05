import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import type { SharedProps } from '../types';

/** Mirrors Spatie's `@can` / `@role` checks. Only hides UI: routes enforce the real check. */
export function usePermissions() {
    const page = usePage<SharedProps>();
    const permissions = computed(() => new Set(page.props.auth.permissions));
    const roles = computed(() => new Set(page.props.auth.roles));

    return {
        can: (permission: string) => permissions.value.has(permission),
        hasRole: (role: string) => roles.value.has(role),
    };
}
