import { useState } from 'react';

import { formatDuration, formatTimeRange } from '@/lib/format';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Bucket } from '@/types';

interface Props {
    buckets: Bucket[];
    label: string;
    className?: string;
}

export function UptimeBar({ buckets, label, className }: Props) {
    const [hovered, setHovered] = useState<number | null>(null);
    const length = buckets.length > 1 ? buckets[1].starts_at - buckets[0].starts_at : 0;
    const active = hovered === null ? null : buckets[hovered];

    return (
        <div className={cn('relative', className)} onPointerLeave={() => setHovered(null)}>
            <div role="img" aria-label={label} className="flex h-7 items-stretch gap-0.5">
                {buckets.map((bucket, index) => (
                    <span
                        key={bucket.starts_at}
                        onPointerEnter={() => setHovered(index)}
                        className={cn(
                            'flex-1 rounded-[2px] transition-[opacity,transform] duration-150 motion-reduce:transition-none',
                            color(bucket),
                            hovered !== null && hovered !== index && 'opacity-40',
                            hovered === index && 'scale-y-115',
                        )}
                    />
                ))}
            </div>

            {active && hovered !== null && (
                <div
                    role="tooltip"
                    className="pointer-events-none absolute bottom-full z-20 mb-2 -translate-x-1/2 rounded-md border bg-popover px-2.5 py-1.5 font-mono text-xs whitespace-nowrap text-popover-foreground shadow-md"
                    style={{ left: `clamp(4.5rem, ${((hovered + 0.5) / buckets.length) * 100}%, calc(100% - 4.5rem))` }}
                >
                    <div className="text-muted-foreground">{formatTimeRange(active.starts_at, length)}</div>
                    {active.checks === 0 ? (
                        <div>{t('monitors.bar.noData')}</div>
                    ) : (
                        <>
                            <div>{t('monitors.bar.checks', { count: active.checks })}</div>
                            {active.failures > 0 && (
                                <div className="text-status-down">
                                    {t('monitors.bar.failed', { count: active.failures })}
                                </div>
                            )}
                            {active.avg_response_ms !== null && (
                                <div>
                                    {t('monitors.bar.average', { duration: formatDuration(active.avg_response_ms) })}
                                </div>
                            )}
                        </>
                    )}
                </div>
            )}
        </div>
    );
}

function color(bucket: Bucket): string {
    if (bucket.checks === 0) {
        return 'bg-border';
    }

    if (bucket.failures === 0) {
        return 'bg-status-up';
    }

    return bucket.failures === bucket.checks ? 'bg-status-down' : 'bg-status-degraded';
}
