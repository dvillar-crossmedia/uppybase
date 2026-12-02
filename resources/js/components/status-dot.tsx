import { cn } from '@/lib/utils';
import type { MonitorStatus } from '@/types';

export type DisplayStatus = MonitorStatus | 'paused';

const colors: Record<DisplayStatus, string> = {
    up: 'bg-status-up',
    down: 'bg-status-down',
    pending: 'bg-status-paused',
    paused: 'bg-status-paused',
};

export function StatusDot({ status, className }: { status: DisplayStatus; className?: string }) {
    return (
        <span className={cn('relative flex size-2.5 shrink-0', className)}>
            {status === 'up' && (
                <span className="absolute inset-0 rounded-full bg-status-up motion-safe:animate-status-pulse" />
            )}
            <span className={cn('relative size-2.5 rounded-full', colors[status])} />
        </span>
    );
}
