import { cn } from '@/lib/utils';
import type { MonitorStatus } from '@/types';

export type DisplayStatus = MonitorStatus | 'paused';

const colors: Record<DisplayStatus, string> = {
    up: 'bg-status-up',
    down: 'bg-status-down',
    pending: 'bg-status-paused',
    paused: 'bg-status-paused',
};

interface Props {
    status: DisplayStatus;
    className?: string;
    /** Skips the pulse, for dots that mark a past moment rather than live state. */
    still?: boolean;
}

export function StatusDot({ status, className, still = false }: Props) {
    return (
        <span className={cn('relative flex size-2.5 shrink-0', className)}>
            {status === 'up' && !still && (
                <span className="absolute inset-0 rounded-full bg-status-up motion-safe:animate-status-pulse" />
            )}
            <span
                className={cn(
                    'relative size-full rounded-full transition-colors duration-500 motion-reduce:transition-none',
                    colors[status],
                )}
            />
        </span>
    );
}
