import { usePage } from '@inertiajs/react';
import { CircleAlert, CircleCheck, X } from 'lucide-react';
import { useEffect, useState } from 'react';

import { t, type MessageKey } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Toast } from '@/types';

/** Shows the one-time message a handler flashed for this page. */
export function Toaster() {
    const flashed = (usePage().flash as { toast?: Toast } | undefined)?.toast;
    const [toast, setToast] = useState<Toast | null>(null);

    useEffect(() => {
        if (!flashed) {
            return;
        }

        setToast(flashed);

        // Failures carry detail worth reading, so they stay until dismissed.
        if (flashed.kind === 'error') {
            return;
        }

        const timer = setTimeout(() => setToast(null), 4000);

        return () => clearTimeout(timer);
    }, [flashed]);

    if (!toast) {
        return null;
    }

    const Icon = toast.kind === 'error' ? CircleAlert : CircleCheck;

    return (
        <div
            role={toast.kind === 'error' ? 'alert' : 'status'}
            className="fixed right-4 bottom-4 z-40 flex max-w-sm items-start gap-3 rounded-lg border bg-popover px-4 py-3 text-sm text-popover-foreground shadow-lg motion-safe:animate-in motion-safe:fade-in motion-safe:slide-in-from-bottom-2"
        >
            <Icon
                className={cn('mt-0.5 size-4 shrink-0', toast.kind === 'error' ? 'text-status-down' : 'text-status-up')}
            />
            <div className="min-w-0">
                <p className="font-medium">{t(`toasts.${toast.key}` as MessageKey, { name: toast.name })}</p>
                {toast.detail && (
                    <p className="mt-1 font-mono text-xs break-words text-muted-foreground">{toast.detail}</p>
                )}
            </div>
            <button
                type="button"
                aria-label={t('toasts.dismiss')}
                onClick={() => setToast(null)}
                className="-mr-1 rounded-sm p-0.5 text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50"
            >
                <X className="size-4" />
            </button>
        </div>
    );
}
