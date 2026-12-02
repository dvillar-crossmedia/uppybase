import { cn } from '@/lib/utils';

interface Props {
    className?: string;
    /** Pulses the status dot, for places that show live data. */
    live?: boolean;
}

export function Logo({ className, live = false }: Props) {
    return (
        <svg viewBox="0 0 64 64" fill="none" aria-hidden="true" className={cn('size-7', className)}>
            <path d="M15 12V34a16 16 0 0 0 32 0V29" stroke="var(--brand)" strokeWidth="9" strokeLinecap="round" />
            {live && (
                <circle
                    cx="47"
                    cy="13"
                    r="6"
                    fill="var(--status-up)"
                    className="origin-center [transform-box:fill-box] motion-safe:animate-status-pulse"
                />
            )}
            <circle cx="47" cy="13" r="6" fill="var(--status-up)" />
        </svg>
    );
}

export function Wordmark({ className, live }: Props) {
    return (
        <span className={cn('flex items-center gap-2 text-lg font-semibold tracking-tight', className)}>
            <Logo live={live} />
            uppybase
        </span>
    );
}
