import { formatDuration, formatTimeRange } from '@/lib/format';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Bucket } from '@/types';

interface Props {
    bucket: Bucket;
    lengthSeconds: number;
    /** Horizontal centre of the bucket, as a fraction of the container's width. */
    position: number;
    detailed?: boolean;
    className?: string;
}

/** The floating readout shared by the uptime bar and the response chart. */
export function BucketSummary({ bucket, lengthSeconds, position, detailed = false, className }: Props) {
    return (
        <div
            role="tooltip"
            className={cn(
                'pointer-events-none absolute z-20 -translate-x-1/2 rounded-md border bg-popover px-2.5 py-1.5 font-mono text-xs whitespace-nowrap text-popover-foreground shadow-md',
                className,
            )}
            style={{ left: `clamp(5.5rem, ${position * 100}%, calc(100% - 5.5rem))` }}
        >
            <div className="text-muted-foreground">{formatTimeRange(bucket.starts_at, lengthSeconds)}</div>
            {bucket.checks === 0 ? (
                <div>{t('monitors.bar.noData')}</div>
            ) : (
                <>
                    <div>{t('monitors.bar.checks', { count: bucket.checks })}</div>
                    {bucket.failures > 0 && (
                        <div className="text-status-down">{t('monitors.bar.failed', { count: bucket.failures })}</div>
                    )}
                    {bucket.avg_response_ms !== null && (
                        <div>{t('monitors.bar.average', { duration: formatDuration(bucket.avg_response_ms) })}</div>
                    )}
                    {detailed && bucket.min_response_ms !== null && bucket.max_response_ms !== null && (
                        <div className="text-muted-foreground">
                            {t('monitors.show.min', { duration: formatDuration(bucket.min_response_ms) })}
                            {' · '}
                            {t('monitors.show.max', { duration: formatDuration(bucket.max_response_ms) })}
                        </div>
                    )}
                </>
            )}
        </div>
    );
}

export function bucketLength(buckets: Bucket[]): number {
    return buckets.length > 1 ? buckets[1].starts_at - buckets[0].starts_at : 0;
}
