import { Head, Link, router } from '@inertiajs/react';
import { ChevronLeft, FolderClosed, Pause, Pencil, Play, Wrench } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { bucketLength } from '@/components/bucket-summary';
import { EnvironmentLabel } from '@/components/environment-label';
import { filterHref } from '@/components/monitor-filters';
import { ResponseChart } from '@/components/response-chart';
import { Segmented } from '@/components/segmented';
import { StatusDot, displayStatus, statusLabel } from '@/components/status-dot';
import { TagList } from '@/components/tag-chip';
import { Button } from '@/components/ui/button';
import { UptimeBar } from '@/components/uptime-bar';
import { useIsAdmin } from '@/hooks/use-is-admin';
import { useLive } from '@/hooks/use-live';
import { AppLayout } from '@/layouts/app-layout';
import { formatCount, formatDateTime, formatDuration, formatRelative, formatUptime } from '@/lib/format';
import { t } from '@/lib/i18n';
import { formatMoment, formatSchedule } from '@/lib/maintenance';
import { cn } from '@/lib/utils';
import type { CheckResult, MonitorSummary, Range } from '@/types';
import type { MonitorMaintenance } from '@/types/maintenance';

interface Props {
    monitor: MonitorSummary;
    range: Range;
    results: CheckResult[];
    maintenance: MonitorMaintenance[];
}

const ranges = (['24h', '7d', '30d'] as const).map((value) => ({ value, label: t(`monitors.show.range.${value}`) }));

export default function Show({ monitor, range, results, maintenance }: Props) {
    useLive(['monitor', 'results', 'maintenance']);

    const [hovered, setHovered] = useState<number | null>(null);
    const isAdmin = useIsAdmin();
    const status = displayStatus(monitor);
    const uptime = formatUptime(monitor.uptime);
    const url = `/monitors/${monitor.id}`;

    const active = hovered === null ? null : monitor.buckets[hovered];
    const length = bucketLength(monitor.buckets);
    const isInActiveBucket = (result: CheckResult) => {
        const time = new Date(result.checked_at).getTime() / 1000;

        return active !== null && time >= active.starts_at && time < active.starts_at + length;
    };

    return (
        <>
            <Head title={monitor.name} />

            <Link
                href="/"
                className="inline-flex items-center gap-1 text-sm text-muted-foreground transition-colors hover:text-foreground"
            >
                <ChevronLeft className="size-4" /> {t('monitors.back')}
            </Link>

            <div className="mt-2 flex flex-wrap items-start justify-between gap-4">
                <div className="min-w-0">
                    <h1 className="flex items-center gap-3 text-2xl font-semibold tracking-tight">
                        <StatusDot status={status} className="size-3" />
                        <span className="truncate" style={{ viewTransitionName: `monitor-${monitor.id}` }}>
                            {monitor.name}
                        </span>
                        {monitor.environment && (
                            <EnvironmentLabel name={monitor.environment.name} className="min-w-10 shrink-[99]" />
                        )}
                    </h1>
                    <p className="mt-1 flex min-w-0 items-center gap-1.5 font-mono text-sm text-muted-foreground">
                        {monitor.group && (
                            <>
                                <Link
                                    href={filterHref({ group: monitor.group.name })}
                                    aria-label={t('monitors.group.show', { name: monitor.group.name })}
                                    className="flex min-w-0 shrink-[99] items-center gap-1 rounded-sm font-sans text-foreground outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                >
                                    <FolderClosed className="size-3.5 shrink-0 text-muted-foreground" />
                                    <span className="truncate">{monitor.group.name}</span>
                                </Link>
                                <span aria-hidden className="text-subtle">
                                    ·
                                </span>
                            </>
                        )}
                        <span className="text-subtle">{t(`monitors.kind.${monitor.kind}`)}</span>
                        {monitor.target && <span className="truncate">{monitor.target}</span>}
                    </p>
                    <TagList tags={monitor.tags} className="mt-2" />
                </div>
                {isAdmin && (
                    <div className="flex items-center gap-2">
                        <Button
                            variant="outline"
                            size="sm"
                            onClick={() =>
                                router.visit(`${url}/pause`, {
                                    method: monitor.paused ? 'delete' : 'post',
                                    preserveScroll: true,
                                })
                            }
                        >
                            {monitor.paused ? <Play /> : <Pause />}
                            {t(monitor.paused ? 'monitors.show.resume' : 'monitors.show.pause')}
                        </Button>
                        <Button variant="outline" size="sm" asChild>
                            <Link href={`${url}/edit`}>
                                <Pencil /> {t('monitors.show.edit')}
                            </Link>
                        </Button>
                    </div>
                )}
            </div>

            {maintenance.length > 0 && <PlannedMaintenance windows={maintenance} />}

            <dl className="mt-6 grid grid-cols-2 gap-3 lg:grid-cols-4">
                <Stat
                    label={t('monitors.show.status')}
                    value={statusLabel(status)}
                    detail={
                        monitor.status_changed_at
                            ? t('monitors.show.since', { time: formatRelative(monitor.status_changed_at) })
                            : undefined
                    }
                />
                <Stat label={t('monitors.show.uptime')} value={uptime} />
                <Stat label={t('monitors.show.response')} value={formatDuration(monitor.avg_response_ms)} />
                <Stat
                    label={t('monitors.show.checks')}
                    value={formatCount(monitor.checks)}
                    detail={
                        monitor.failures > 0
                            ? t('monitors.show.failed', { count: formatCount(monitor.failures) })
                            : undefined
                    }
                />
            </dl>

            <section className="mt-3 rounded-xl border bg-card p-5">
                <div className="flex items-center justify-between gap-4">
                    <h2 className="text-sm font-semibold">{t('monitors.show.responseTime')}</h2>
                    <Segmented<Range>
                        label={t('monitors.show.range.label')}
                        value={range}
                        options={ranges}
                        onChange={(next) =>
                            router.get(
                                url,
                                { range: next },
                                { preserveScroll: true, preserveState: true, replace: true },
                            )
                        }
                    />
                </div>

                <div className="mt-4">
                    <ResponseChart
                        buckets={monitor.buckets}
                        label={t('monitors.show.responseTime')}
                        hovered={hovered}
                        onHover={setHovered}
                    />
                    <UptimeBar
                        buckets={monitor.buckets}
                        label={t('monitors.bar.label', { uptime })}
                        hovered={hovered}
                        onHover={setHovered}
                        className="mt-2"
                    />
                </div>
            </section>

            <section className="mt-3 rounded-xl border bg-card">
                <h2 className="border-b px-5 py-3 text-sm font-semibold">{t('monitors.show.recent')}</h2>
                {results.length === 0 ? (
                    <p className="px-5 py-10 text-center text-sm text-muted-foreground">
                        {t('monitors.show.noResults')}
                    </p>
                ) : (
                    <ul className="divide-y text-sm">
                        {results.map((result) => (
                            <li
                                key={result.id}
                                className={cn(
                                    'grid grid-cols-[auto_11rem_5rem_minmax(0,1fr)] items-center gap-x-4 gap-y-2 px-5 py-2.5 transition-colors',
                                    isInActiveBucket(result) && 'bg-brand-soft',
                                )}
                            >
                                <StatusDot status={result.up ? 'up' : 'down'} still />
                                <time dateTime={result.checked_at} className="font-mono text-muted-foreground">
                                    {formatDateTime(result.checked_at)}
                                </time>
                                <span className="text-right font-mono tabular-nums">
                                    {formatDuration(result.response_time_ms)}
                                </span>
                                <span
                                    className={cn('truncate text-muted-foreground', !result.up && 'text-status-down')}
                                >
                                    {result.message}
                                </span>
                                {result.response && (
                                    <details className="col-span-full min-w-0">
                                        <summary className="cursor-pointer text-xs text-muted-foreground hover:text-foreground">
                                            {t('monitors.show.savedResponse')}
                                        </summary>
                                        <pre className="mt-2 max-h-64 overflow-auto rounded-md border bg-background p-3 font-mono text-xs break-all whitespace-pre-wrap">
                                            {result.response}
                                        </pre>
                                    </details>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </>
    );
}

Show.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function PlannedMaintenance({ windows }: { windows: MonitorMaintenance[] }) {
    return (
        <section
            aria-label={t('maintenance.monitor.title')}
            className="mt-6 grid gap-2 rounded-xl border border-status-maintenance/40 bg-status-maintenance/10 px-5 py-4"
        >
            {windows.map((window) => (
                <div key={window.id} className="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm">
                    <Wrench className="size-4 shrink-0 text-status-maintenance" />
                    <span className="font-medium">{window.title}</span>
                    <span className="text-muted-foreground">
                        {window.active
                            ? t('maintenance.monitor.active', { time: formatMoment(window.ends_at) })
                            : t('maintenance.monitor.upcoming', { time: formatMoment(window.starts_at) })}
                    </span>
                    {window.recurrence && (
                        <span className="font-mono text-xs text-subtle">{formatSchedule(window.recurrence)}</span>
                    )}
                </div>
            ))}
        </section>
    );
}

function Stat({ label, value, detail }: { label: string; value: string; detail?: string }) {
    return (
        <div className="rounded-xl border bg-card px-5 py-4">
            <dt className="text-xs font-medium tracking-wide text-subtle uppercase">{label}</dt>
            <dd className="mt-1 flex items-baseline gap-2">
                <span className="font-mono text-xl font-medium tabular-nums">{value}</span>
                {detail && <span className="truncate text-xs text-muted-foreground">{detail}</span>}
            </dd>
        </div>
    );
}
