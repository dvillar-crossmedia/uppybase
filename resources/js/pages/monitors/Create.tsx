import type { ReactNode } from 'react';

import { MonitorForm } from '@/components/monitor-form';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { Channel, MonitorEnvironment, MonitorFormData, MonitorGroup } from '@/types';
import type { Tag } from '@/types/tags';

interface Props {
    monitor: MonitorFormData;
    tagOptions: Tag[];
    groupOptions: MonitorGroup[];
    environmentOptions: MonitorEnvironment[];
    channels: Channel[];
}

export default function Create({ monitor, tagOptions, groupOptions, environmentOptions, channels }: Props) {
    return (
        <FormPage title={t('monitors.create.title')}>
            <MonitorForm
                monitor={monitor}
                tagOptions={tagOptions}
                groupOptions={groupOptions}
                environmentOptions={environmentOptions}
                channels={channels}
                submitLabel={t('monitors.create.submit')}
            />
        </FormPage>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
