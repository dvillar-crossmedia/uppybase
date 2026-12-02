import type { ReactNode } from 'react';

import { MaintenanceWindowForm } from '@/components/maintenance-window-form';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { MonitorOption } from '@/types';
import type { MaintenanceWindowFormData } from '@/types/maintenance';

export default function Create({ window, monitors }: { window: MaintenanceWindowFormData; monitors: MonitorOption[] }) {
    return (
        <FormPage title={t('maintenance.create.title')} back={{ href: '/maintenance', label: t('maintenance.back') }}>
            <MaintenanceWindowForm window={window} monitors={monitors} submitLabel={t('maintenance.create.submit')} />
        </FormPage>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
