import { Head } from '@inertiajs/react';
import { Activity } from 'lucide-react';
import type { ReactNode } from 'react';

import { AppLayout } from '@/layouts/app-layout';
import { t } from '@/lib/i18n';

export default function Dashboard() {
    return (
        <>
            <Head title={t('monitors.title')} />
            <h1 className="text-2xl font-semibold tracking-tight">{t('monitors.title')}</h1>

            <div className="mt-6 flex flex-col items-center gap-3 rounded-xl border border-dashed px-6 py-20 text-center">
                <span className="flex size-10 items-center justify-center rounded-full bg-brand-soft text-brand">
                    <Activity className="size-5" />
                </span>
                <h2 className="font-medium">{t('monitors.empty.title')}</h2>
                <p className="max-w-sm text-sm text-muted-foreground">{t('monitors.empty.description')}</p>
            </div>
        </>
    );
}

Dashboard.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
