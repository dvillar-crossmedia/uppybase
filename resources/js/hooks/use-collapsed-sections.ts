import { useEffect, useState } from 'react';

const storageKey = 'overview.collapsed-sections';

/** Which overview sections this viewer folded away. It is a convenience, so blocked storage only means it doesn't last. */
export function useCollapsedSections() {
    const [collapsed, setCollapsed] = useState<string[]>([]);

    // Read after mounting, so the server render and the first client render agree...
    useEffect(() => {
        try {
            const stored: unknown = JSON.parse(localStorage.getItem(storageKey) ?? '[]');

            if (Array.isArray(stored)) {
                setCollapsed(stored.filter((id): id is string => typeof id === 'string'));
            }
        } catch {
            // Unreadable or blocked storage leaves every section open.
        }
    }, []);

    function toggle(id: string) {
        const next = collapsed.includes(id) ? collapsed.filter((existing) => existing !== id) : [...collapsed, id];

        setCollapsed(next);

        try {
            localStorage.setItem(storageKey, JSON.stringify(next));
        } catch {
            // Storage can be blocked; the choice then lasts for this page only.
        }
    }

    return { isCollapsed: (id: string) => collapsed.includes(id), toggle };
}
