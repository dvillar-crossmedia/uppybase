import { useLayoutEffect, useSyncExternalStore } from 'react';

export type ThemePreference = 'light' | 'dark' | 'system';

const systemPrefersLight = '(prefers-color-scheme: light)';
const listeners = new Set<() => void>();

/** The theme preference is shared, so every toggle and the command palette stay in sync. */
export function useTheme() {
    const preference = useSyncExternalStore(subscribe, stored, () => 'system' as const);

    return { preference, choose };
}

/** Shows the page in one theme whatever the visitor prefers, for as long as it is mounted. */
export function useForcedTheme(theme: 'light' | 'dark' | null) {
    useLayoutEffect(() => {
        if (!theme) {
            return;
        }

        apply(theme);

        return () => apply(stored());
    }, [theme]);
}

function choose(next: ThemePreference) {
    try {
        localStorage.setItem('theme', next);
    } catch {
        // Storage can be blocked; the choice then lasts for this page only.
    }

    apply(next);
    listeners.forEach((notify) => notify());
}

function subscribe(notify: () => void) {
    const media = window.matchMedia(systemPrefersLight);
    const follow = () => {
        if (stored() === 'system') {
            apply('system');
        }
    };

    listeners.add(notify);
    media.addEventListener('change', follow);

    return () => {
        listeners.delete(notify);
        media.removeEventListener('change', follow);
    };
}

function stored(): ThemePreference {
    try {
        const value = localStorage.getItem('theme');

        return value === 'light' || value === 'dark' ? value : 'system';
    } catch {
        return 'system';
    }
}

function apply(preference: ThemePreference) {
    const theme =
        preference === 'system' ? (window.matchMedia(systemPrefersLight).matches ? 'light' : 'dark') : preference;

    document.documentElement.dataset.theme = theme;
}
