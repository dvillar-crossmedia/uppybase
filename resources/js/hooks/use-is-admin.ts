import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** Whether to show controls that change things. The server enforces the same rule on every request. */
export function useIsAdmin(): boolean {
    return usePage<SharedProps>().props.auth.user?.role === 'admin';
}
