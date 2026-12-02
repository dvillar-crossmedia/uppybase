import type { ReactNode } from 'react';

import { StatusPageForm } from '@/components/status-page-form';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { MonitorOption, StatusPageFormData } from '@/types';

export default function Create({ page, monitors }: { page: StatusPageFormData; monitors: MonitorOption[] }) {
    return (
        <FormPage title={t('statusPages.create.title')} back={{ href: '/status-pages', label: t('statusPages.back') }}>
            <StatusPageForm page={page} monitors={monitors} submitLabel={t('statusPages.create.submit')} />
        </FormPage>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
