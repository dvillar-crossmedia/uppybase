import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Field } from '@/components/field';
import { Section } from '@/components/section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { keepErrorsInView } from '@/lib/form';
import { t } from '@/lib/i18n';
import { fromLocalInput, timeZoneName, toLocalInput } from '@/lib/maintenance';
import type { MonitorOption } from '@/types';
import type { MaintenanceWindowFormData } from '@/types/maintenance';

interface Props {
    window: MaintenanceWindowFormData;
    monitors: MonitorOption[];
    submitLabel: string;
}

export function MaintenanceWindowForm({ window, monitors, submitLabel }: Props) {
    const form = useForm<MaintenanceWindowFormData>({
        ...window,
        description: window.description ?? '',
        starts_at: toLocalInput(window.starts_at),
        ends_at: toLocalInput(window.ends_at),
    });
    const { data, errors } = form;

    form.transform((values) => ({
        ...values,
        starts_at: fromLocalInput(values.starts_at),
        ends_at: fromLocalInput(values.ends_at),
    }));

    function submit(event: FormEvent) {
        event.preventDefault();

        if (window.id) {
            form.put(`/maintenance/${window.id}`, keepErrorsInView);
        } else {
            form.post('/maintenance', keepErrorsInView);
        }
    }

    function toggle(id: string, checked: boolean) {
        form.setData(
            'monitor_ids',
            checked ? [...data.monitor_ids, id] : data.monitor_ids.filter((existing) => existing !== id),
        );
    }

    return (
        <form onSubmit={submit} className="grid gap-6">
            <Section title={t('maintenance.form.details')}>
                <Field
                    name="title"
                    label={t('maintenance.form.title')}
                    placeholder={t('maintenance.form.titlePlaceholder')}
                    value={data.title}
                    error={errors.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                />
                <Field
                    name="description"
                    label={t('maintenance.form.description')}
                    hint={t('maintenance.form.descriptionHint')}
                    value={data.description ?? ''}
                    error={errors.description}
                    onChange={(event) => form.setData('description', event.target.value)}
                />
            </Section>

            <Section
                title={t('maintenance.form.schedule')}
                description={t('maintenance.form.scheduleHint', { zone: timeZoneName() })}
            >
                <div className="grid gap-4 sm:grid-cols-2">
                    <Field
                        type="datetime-local"
                        name="starts_at"
                        label={t('maintenance.form.startsAt')}
                        value={data.starts_at ?? ''}
                        error={errors.starts_at}
                        onChange={(event) => form.setData('starts_at', event.target.value)}
                    />
                    <Field
                        type="datetime-local"
                        name="ends_at"
                        label={t('maintenance.form.endsAt')}
                        value={data.ends_at ?? ''}
                        min={data.starts_at ?? undefined}
                        error={errors.ends_at}
                        onChange={(event) => form.setData('ends_at', event.target.value)}
                    />
                </div>
            </Section>

            <Section title={t('maintenance.form.monitors')} description={t('maintenance.form.monitorsHint')}>
                <div className="flex items-start gap-2">
                    <Checkbox
                        id="all_monitors"
                        checked={data.all_monitors}
                        onCheckedChange={(checked) => form.setData('all_monitors', checked === true)}
                        className="mt-0.5"
                    />
                    <div className="grid gap-1">
                        <Label htmlFor="all_monitors">{t('maintenance.form.allMonitors')}</Label>
                        <p className="text-sm text-muted-foreground">{t('maintenance.form.allMonitorsHint')}</p>
                    </div>
                </div>

                {!data.all_monitors &&
                    (monitors.length === 0 ? (
                        <p className="text-sm text-muted-foreground">{t('maintenance.form.noMonitors')}</p>
                    ) : (
                        <ul className="grid gap-1">
                            {monitors.map((monitor) => (
                                <li key={monitor.id}>
                                    <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent">
                                        <Checkbox
                                            checked={data.monitor_ids.includes(monitor.id)}
                                            onCheckedChange={(checked) => toggle(monitor.id, checked === true)}
                                        />
                                        <span className="text-sm font-medium">{monitor.name}</span>
                                        <span className="font-mono text-xs text-subtle">
                                            {t(`monitors.kind.${monitor.kind}`)}
                                        </span>
                                    </label>
                                </li>
                            ))}
                        </ul>
                    ))}
                {errors.monitor_ids && <p className="text-sm text-destructive">{errors.monitor_ids}</p>}
            </Section>

            <div className="flex items-center justify-end gap-2">
                <Button variant="ghost" asChild>
                    <Link href="/maintenance">{t('maintenance.cancel')}</Link>
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}
