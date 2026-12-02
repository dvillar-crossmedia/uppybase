import { Head, Link } from '@inertiajs/react';
import { ExternalLink, Globe, PanelTop, Plus } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { t } from '@/lib/i18n';
import type { StatusPageSummary } from '@/types';

export default function Index({ pages }: { pages: StatusPageSummary[] }) {
    return (
        <>
            <Head title={t('statusPages.title')} />

            <div className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight">{t('statusPages.title')}</h1>
                    <p className="mt-1 text-sm text-muted-foreground">{t('statusPages.description')}</p>
                </div>
                <Button asChild size="sm">
                    <Link href="/status-pages/create">
                        <Plus /> {t('statusPages.new')}
                    </Link>
                </Button>
            </div>

            {pages.length === 0 ? (
                <div className="mt-6 flex flex-col items-center gap-3 rounded-xl border border-dashed px-6 py-20 text-center">
                    <span className="flex size-10 items-center justify-center rounded-full bg-brand-soft text-brand">
                        <PanelTop className="size-5" />
                    </span>
                    <h2 className="font-medium">{t('statusPages.empty.title')}</h2>
                    <p className="max-w-sm text-sm text-muted-foreground">{t('statusPages.empty.description')}</p>
                </div>
            ) : (
                <ul className="mt-6 divide-y rounded-xl border bg-card">
                    {pages.map((page) => (
                        <li key={page.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                            <div className="min-w-0 flex-1">
                                <div className="flex items-center gap-2">
                                    <span className="truncate font-medium">{page.name}</span>
                                    {!page.published && (
                                        <span className="rounded-full border px-1.5 text-[11px] text-muted-foreground">
                                            {t('statusPages.draft')}
                                        </span>
                                    )}
                                </div>
                                <div className="flex flex-wrap items-center gap-x-3 font-mono text-xs text-muted-foreground">
                                    <span>/status/{page.slug}</span>
                                    {page.custom_domain && (
                                        <span className="flex items-center gap-1">
                                            <Globe className="size-3" />
                                            https://{page.custom_domain}
                                        </span>
                                    )}
                                    <span className="text-subtle">
                                        {t('statusPages.monitors', { count: page.monitors_count })}
                                    </span>
                                </div>
                            </div>
                            {page.published && (
                                <Button variant="outline" size="sm" asChild>
                                    <a href={`/status/${page.slug}`} target="_blank" rel="noreferrer">
                                        <ExternalLink /> {t('statusPages.view')}
                                    </a>
                                </Button>
                            )}
                            <Button variant="outline" size="sm" asChild>
                                <Link href={`/status-pages/${page.id}/edit`}>{t('statusPages.edit')}</Link>
                            </Button>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
