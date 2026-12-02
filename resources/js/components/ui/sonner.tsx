import { CircleAlert, CircleCheck, Info, LoaderCircle, TriangleAlert } from 'lucide-react';
import type { CSSProperties } from 'react';
import { Toaster as Sonner, type ToasterProps } from 'sonner';

/**
 * The app's toasts. Colors come from the brand tokens, so each variant follows the theme:
 * success, info, warning and error differ by icon and accent, not by a flood of color.
 */
function Toaster(props: ToasterProps) {
    return (
        <Sonner
            position="bottom-right"
            closeButton
            icons={{
                success: <CircleCheck className="size-4 text-status-up" />,
                info: <Info className="size-4 text-brand" />,
                warning: <TriangleAlert className="size-4 text-status-degraded" />,
                error: <CircleAlert className="size-4 text-status-down" />,
                loading: <LoaderCircle className="size-4 animate-spin text-muted-foreground" />,
            }}
            toastOptions={{
                classNames: {
                    toast: 'font-sans !items-start !shadow-lg',
                    title: '!font-medium',
                    description: '!text-muted-foreground !font-mono !text-xs break-words',
                    icon: '!mt-0.5',
                    success: '!border-l-2 !border-l-status-up',
                    info: '!border-l-2 !border-l-brand',
                    warning: '!border-l-2 !border-l-status-degraded',
                    error: '!border-l-2 !border-l-status-down',
                },
            }}
            style={
                {
                    '--normal-bg': 'var(--surface-raised)',
                    '--normal-text': 'var(--text)',
                    '--normal-border': 'var(--border)',
                    '--border-radius': 'var(--radius-md)',
                } as CSSProperties
            }
            {...props}
        />
    );
}

export { Toaster };
