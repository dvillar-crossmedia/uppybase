import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

void createInertiaApp({
    serverHead: true,
    title: (title) => (title ? `${title} · uppybase` : 'uppybase'),
    defaults: {
        // Page-to-page navigation animates; background refreshes, form posts and in-place updates do not.
        visitOptions: (_href, options) => {
            const isNavigation = (options.method ?? 'get') === 'get' && !options.only?.length && !options.preserveState;

            return isNavigation ? { ...options, viewTransition: options.viewTransition ?? true } : options;
        },
    },
    progress: {
        color: '#3B82F6',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
