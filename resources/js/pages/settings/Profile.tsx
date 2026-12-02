import { useForm, usePage } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { Field } from '@/components/field';
import { Section } from '@/components/section';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { SettingsLayout } from '@/layouts/settings-layout';
import { keepErrorsInView } from '@/lib/form';
import { t } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function Profile() {
    const user = usePage<SharedProps>().props.auth.user;
    const form = useForm({ name: user?.name ?? '', email: user?.email ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.put('/settings/profile', keepErrorsInView);
    }

    return (
        <SettingsLayout title={t('profile.title')} description={t('profile.description')}>
            <form onSubmit={submit}>
                <Section title={t('profile.details')}>
                    <Field
                        name="name"
                        label={t('profile.name')}
                        value={form.data.name}
                        error={form.errors.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        autoComplete="name"
                        required
                    />
                    <Field
                        name="email"
                        type="email"
                        label={t('profile.email')}
                        hint={t('profile.emailHint')}
                        value={form.data.email}
                        error={form.errors.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        autoComplete="email"
                        required
                    />
                    <div>
                        <Button type="submit" disabled={form.processing}>
                            {t('profile.save')}
                        </Button>
                    </div>
                </Section>
            </form>
        </SettingsLayout>
    );
}

Profile.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;
