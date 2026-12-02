import type { ReactNode } from 'react';

import { ChannelForm } from '@/components/channel-form';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { ChannelFormData } from '@/types';

export default function Create({ channel }: { channel: ChannelFormData }) {
    return (
        <FormPage
            title={t('notifications.create.title')}
            back={{ href: '/notifications', label: t('notifications.back') }}
        >
            <ChannelForm channel={channel} submitLabel={t('notifications.create.submit')} />
        </FormPage>
    );
}

Create.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
