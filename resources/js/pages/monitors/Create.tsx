import type { ReactNode } from 'react';

import { MonitorForm } from '@/components/monitor-form';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { MonitorFormData } from '@/types';

export default function Create({ monitor }: { monitor: MonitorFormData }) {
    return (
        <FormPage title={t('monitors.create.title')}>
            <MonitorForm monitor={monitor} submitLabel={t('monitors.create.submit')} />
        </FormPage>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
