import { Link, useForm } from '@inertiajs/react';
import { Cable, Globe, HeartPulse, Radar, ShieldCheck, Signpost, type LucideIcon } from 'lucide-react';
import type { FormEvent, ReactNode } from 'react';

import { AlertChannelPicker } from '@/components/alert-channel-picker';
import { environmentSuggestions } from '@/components/environment-label';
import { Field } from '@/components/field';
import { NamePicker } from '@/components/name-picker';
import { Section } from '@/components/section';
import { Segmented } from '@/components/segmented';
import { TagInput } from '@/components/tag-input';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { keepErrorsInView } from '@/lib/form';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Channel, DnsRecordType, MonitorEnvironment, MonitorFormData, MonitorGroup, MonitorKind } from '@/types';
import type { Tag } from '@/types/tags';

const kinds: { value: MonitorKind; icon: LucideIcon }[] = [
    { value: 'http', icon: Globe },
    { value: 'tcp', icon: Cable },
    { value: 'ping', icon: Radar },
    { value: 'dns', icon: Signpost },
    { value: 'certificate', icon: ShieldCheck },
    { value: 'push', icon: HeartPulse },
];

const recordTypes = (['A', 'AAAA', 'CNAME', 'MX', 'NS', 'TXT'] as const).map((value) => ({ value, label: value }));

interface Props {
    monitor: MonitorFormData;
    tagOptions: Tag[];
    groupOptions: MonitorGroup[];
    environmentOptions: MonitorEnvironment[];
    channels: Channel[];
    submitLabel: string;
}

export function MonitorForm({ monitor, tagOptions, groupOptions, environmentOptions, channels, submitLabel }: Props) {
    const form = useForm<MonitorFormData>({
        url: '',
        expected_status: '',
        keyword: '',
        json_path: '',
        json_equals: '',
        host: '',
        port: '',
        record_type: 'A',
        expected: '',
        min_days_remaining: 14,
        ...withoutNulls(monitor),
    });
    const { data, errors } = form;
    const isPush = data.kind === 'push';
    const tagError = Object.entries(errors as Record<string, string | undefined>).find(([key]) =>
        key.startsWith('tags'),
    )?.[1];

    function submit(event: FormEvent) {
        event.preventDefault();

        if (monitor.id) {
            form.put(`/monitors/${monitor.id}`, keepErrorsInView);
        } else {
            form.post('/monitors', keepErrorsInView);
        }
    }

    const text = (name: keyof MonitorFormData) => ({
        name,
        value: (data[name] ?? '') as string | number,
        error: errors[name],
        onChange: (event: { target: { value: string } }) => form.setData(name, event.target.value),
    });

    const number = (name: keyof MonitorFormData) => ({
        ...text(name),
        type: 'number',
        inputMode: 'numeric' as const,
        className: 'font-mono',
        onChange: (event: { target: { value: string } }) =>
            form.setData(name, event.target.value === '' ? '' : Number(event.target.value)),
    });

    return (
        <form onSubmit={submit} className="grid gap-6">
            <Section title={t('monitors.form.what')}>
                <div
                    role="radiogroup"
                    aria-label={t('monitors.form.what')}
                    className="grid grid-cols-2 gap-2 sm:grid-cols-3"
                >
                    {kinds.map(({ value, icon: Icon }) => (
                        <button
                            key={value}
                            type="button"
                            role="radio"
                            aria-checked={data.kind === value}
                            onClick={() => form.setData('kind', value)}
                            className={cn(
                                'flex flex-col items-start gap-1 rounded-lg border p-3 text-left transition-colors outline-none hover:border-border-strong focus-visible:ring-[3px] focus-visible:ring-ring/50',
                                data.kind === value && 'border-brand bg-brand-soft hover:border-brand',
                            )}
                        >
                            <span className="flex items-center gap-2 text-sm font-medium">
                                <Icon
                                    className={cn('size-4 text-muted-foreground', data.kind === value && 'text-brand')}
                                />
                                {t(`monitors.kind.${value}`)}
                            </span>
                            <span className="text-xs text-muted-foreground">
                                {t(`monitors.kindDescription.${value}`)}
                            </span>
                        </button>
                    ))}
                </div>
                {errors.kind && <p className="text-sm text-destructive">{errors.kind}</p>}

                <Field
                    {...text('name')}
                    label={t('monitors.form.name')}
                    placeholder={t('monitors.form.namePlaceholder')}
                />

                <TagInput
                    id="tags"
                    value={data.tags}
                    options={tagOptions}
                    error={tagError}
                    onChange={(tags) => form.setData('tags', tags)}
                />

                <div className="grid gap-4 sm:grid-cols-2">
                    <NamePicker
                        id="group"
                        label={t('monitors.group.label')}
                        hint={t('monitors.group.hint')}
                        placeholder={t('monitors.group.placeholder')}
                        value={data.group ?? null}
                        options={groupOptions.map((group) => group.name)}
                        maxLength={64}
                        error={errors.group}
                        onChange={(group) => form.setData('group', group)}
                    />
                    <NamePicker
                        id="environment"
                        label={t('monitors.environment.label')}
                        hint={t('monitors.environment.hint')}
                        placeholder={t('monitors.environment.placeholder')}
                        value={data.environment ?? null}
                        options={environmentSuggestions(environmentOptions.map((environment) => environment.name))}
                        maxLength={32}
                        error={errors.environment}
                        onChange={(environment) => form.setData('environment', environment)}
                    />
                </div>

                {data.kind === 'http' && (
                    <Field
                        {...text('url')}
                        label={t('monitors.form.url')}
                        type="url"
                        placeholder="https://example.com/health"
                        className="font-mono"
                    />
                )}

                {(data.kind === 'tcp' || data.kind === 'certificate') && (
                    <div className="grid gap-4 sm:grid-cols-[1fr_8rem]">
                        <Field
                            {...text('host')}
                            label={t('monitors.form.host')}
                            placeholder="example.com"
                            className="font-mono"
                        />
                        <Field
                            {...number('port')}
                            label={t('monitors.form.port')}
                            placeholder={data.kind === 'certificate' ? '443' : '5432'}
                        />
                    </div>
                )}

                {data.kind === 'ping' && (
                    <Field
                        {...text('host')}
                        label={t('monitors.form.host')}
                        placeholder="example.com"
                        className="font-mono"
                    />
                )}

                {data.kind === 'dns' && (
                    <>
                        <Field
                            {...text('host')}
                            label={t('monitors.form.hostname')}
                            placeholder="example.com"
                            className="font-mono"
                        />
                        <div className="grid gap-2">
                            <Label>{t('monitors.form.recordType')}</Label>
                            <div>
                                <Segmented<DnsRecordType>
                                    label={t('monitors.form.recordType')}
                                    value={data.record_type}
                                    options={recordTypes}
                                    onChange={(value) => form.setData('record_type', value)}
                                />
                            </div>
                            {errors.record_type && <p className="text-sm text-destructive">{errors.record_type}</p>}
                        </div>
                        <Field
                            {...text('expected')}
                            label={t('monitors.form.expected')}
                            hint={t('monitors.form.expectedHint')}
                            className="font-mono"
                        />
                    </>
                )}

                {data.kind === 'certificate' && (
                    <Suffixed suffix={t('monitors.form.days')}>
                        <Field {...number('min_days_remaining')} label={t('monitors.form.minDaysRemaining')} />
                    </Suffixed>
                )}

                {isPush && !monitor.id && (
                    <p className="text-sm text-muted-foreground">{t('monitors.form.pushHint')}</p>
                )}
            </Section>

            {data.kind === 'http' && (
                <Section title={t('monitors.form.assertions')} description={t('monitors.form.assertionsHint')}>
                    <div className="grid gap-4 sm:grid-cols-[10rem_1fr]">
                        <Field
                            {...number('expected_status')}
                            label={t('monitors.form.expectedStatus')}
                            placeholder="2xx"
                        />
                        <Field
                            {...text('keyword')}
                            label={t('monitors.form.keyword')}
                            hint={t('monitors.form.keywordHint')}
                        />
                    </div>
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field
                            {...text('json_path')}
                            label={t('monitors.form.jsonPath')}
                            hint={t('monitors.form.jsonPathHint')}
                            className="font-mono"
                        />
                        <Field {...text('json_equals')} label={t('monitors.form.jsonEquals')} className="font-mono" />
                    </div>
                </Section>
            )}

            <Section title={t('monitors.form.schedule')}>
                <div className="grid gap-4 sm:grid-cols-2">
                    <Suffixed suffix={t('monitors.form.seconds')}>
                        <Field
                            {...number('interval_seconds')}
                            label={t(isPush ? 'monitors.form.pushInterval' : 'monitors.form.interval')}
                            min={20}
                        />
                    </Suffixed>
                    <Suffixed suffix={t('monitors.form.seconds')}>
                        <Field
                            {...number('timeout_seconds')}
                            label={t(isPush ? 'monitors.form.pushTimeout' : 'monitors.form.timeout')}
                            min={1}
                        />
                    </Suffixed>
                </div>
                {!isPush && (
                    <div className="sm:max-w-[calc(50%-0.5rem)]">
                        <Field
                            {...number('retries')}
                            label={t('monitors.form.retries')}
                            hint={t('monitors.form.retriesHint')}
                            min={0}
                        />
                    </div>
                )}
            </Section>

            <Section title={t('monitors.alerts.title')} description={t('monitors.alerts.description')}>
                <AlertChannelPicker
                    channels={channels}
                    all={data.alert_all_channels}
                    selected={data.notification_channel_ids}
                    onChange={(all, selected) =>
                        form.setData({ ...data, alert_all_channels: all, notification_channel_ids: selected })
                    }
                />
            </Section>

            <div className="flex items-center justify-end gap-2">
                <Button variant="ghost" asChild>
                    <Link href="/">{t('monitors.cancel')}</Link>
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}

function Suffixed({ suffix, children }: { suffix: string; children: ReactNode }) {
    return (
        <div className="relative">
            {children}
            <span className="pointer-events-none absolute top-[2.05rem] right-3 text-sm text-subtle">{suffix}</span>
        </div>
    );
}

function withoutNulls(monitor: MonitorFormData): MonitorFormData {
    return Object.fromEntries(Object.entries(monitor).filter(([, value]) => value !== null)) as MonitorFormData;
}
