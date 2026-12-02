import { usePoll } from '@inertiajs/react';

/**
 * Keeps the given page props fresh. Pages only call this hook, so swapping polling for
 * websockets later happens here without touching them.
 */
export function useLive(props: string[], intervalMs = 5000) {
    usePoll(intervalMs, { only: props });
}
