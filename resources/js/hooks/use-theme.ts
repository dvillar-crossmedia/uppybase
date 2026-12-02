import { useEffect, useState } from 'react';

export type ThemePreference = 'light' | 'dark' | 'system';

const systemPrefersLight = '(prefers-color-scheme: light)';

export function useTheme() {
    const [preference, setPreference] = useState<ThemePreference>('system');

    useEffect(() => setPreference(stored()), []);

    useEffect(() => {
        if (preference !== 'system') {
            return;
        }

        const media = window.matchMedia(systemPrefersLight);
        const follow = () => apply('system');

        media.addEventListener('change', follow);

        return () => media.removeEventListener('change', follow);
    }, [preference]);

    function choose(next: ThemePreference) {
        try {
            localStorage.setItem('theme', next);
        } catch {
            // Storage can be blocked; the choice then lasts for this page only.
        }

        apply(next);
        setPreference(next);
    }

    return { preference, choose };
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
