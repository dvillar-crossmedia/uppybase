import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { channelIcons, channelKinds } from '@/components/channel-icon';
import { Field } from '@/components/field';
import { Section } from '@/components/section';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { keepErrorsInView } from '@/lib/form';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { ChannelFormData } from '@/types';

interface Props {
    channel: ChannelFormData;
    submitLabel: string;
}

export function ChannelForm({ channel, submitLabel }: Props) {
    const form = useForm<ChannelFormData>({
        to: '',
        webhook_url: '',
        url: '',
        bot_token: '',
        chat_id: '',
        topic: '',
        access_token: '',
        routing_key: '',
        ...channel,
    });
    const { data, errors } = form;

    function submit(event: FormEvent) {
        event.preventDefault();

        if (channel.id) {
            form.put(`/notifications/${channel.id}`, keepErrorsInView);
        } else {
            form.post('/notifications', keepErrorsInView);
        }
    }

    const text = (
        name:
            | 'name'
            | 'to'
            | 'webhook_url'
            | 'url'
            | 'bot_token'
            | 'chat_id'
            | 'topic'
            | 'access_token'
            | 'routing_key',
    ) => ({
        name,
        value: data[name] ?? '',
        error: errors[name],
        onChange: (event: { target: { value: string } }) => form.setData(name, event.target.value),
    });

    return (
        <form onSubmit={submit} className="grid gap-6">
            <Section title={t('notifications.form.where')}>
                <div
                    role="radiogroup"
                    aria-label={t('notifications.form.where')}
                    className="grid grid-cols-2 gap-2 sm:grid-cols-3"
                >
                    {channelKinds.map((kind) => {
                        const Icon = channelIcons[kind];

                        return (
                            <button
                                key={kind}
                                type="button"
                                role="radio"
                                aria-checked={data.kind === kind}
                                onClick={() => form.setData('kind', kind)}
                                className={cn(
                                    'flex flex-col items-start gap-1 rounded-lg border p-3 text-left transition-colors outline-none hover:border-border-strong focus-visible:ring-[3px] focus-visible:ring-ring/50',
                                    data.kind === kind && 'border-brand bg-brand-soft hover:border-brand',
                                )}
                            >
                                <span className="flex items-center gap-2 text-sm font-medium">
                                    <Icon
                                        className={cn(
                                            'size-4 text-muted-foreground',
                                            data.kind === kind && 'text-brand',
                                        )}
                                    />
                                    {t(`notifications.kind.${kind}`)}
                                </span>
                                <span className="text-xs text-muted-foreground">
                                    {t(`notifications.kindDescription.${kind}`)}
                                </span>
                            </button>
                        );
                    })}
                </div>
                {errors.kind && <p className="text-sm text-destructive">{errors.kind}</p>}

                <Field
                    {...text('name')}
                    label={t('notifications.form.name')}
                    placeholder={t('notifications.form.namePlaceholder')}
                />

                {data.kind === 'email' && (
                    <Field
                        {...text('to')}
                        type="email"
                        label={t('notifications.form.to')}
                        hint={t('notifications.form.toHint')}
                        placeholder="ops@example.com"
                    />
                )}

                {(data.kind === 'slack' || data.kind === 'discord' || data.kind === 'teams') && (
                    <Field
                        {...text('webhook_url')}
                        type="url"
                        label={t('notifications.form.webhookUrl')}
                        hint={t(`notifications.form.${data.kind}Hint`)}
                        className="font-mono"
                    />
                )}

                {data.kind === 'ntfy' && (
                    <>
                        <div className="grid gap-4 sm:grid-cols-2">
                            <Field
                                {...text('topic')}
                                label={t('notifications.form.topic')}
                                hint={t('notifications.form.topicHint')}
                                className="font-mono"
                                autoComplete="off"
                            />
                            <Field
                                {...text('url')}
                                type="url"
                                label={t('notifications.form.server')}
                                hint={t('notifications.form.serverHint')}
                                placeholder="https://ntfy.sh"
                                className="font-mono"
                            />
                        </div>
                        <Field
                            {...text('access_token')}
                            label={t('notifications.form.accessToken')}
                            hint={t('notifications.form.accessTokenHint')}
                            className="font-mono"
                            autoComplete="off"
                        />
                    </>
                )}

                {data.kind === 'pagerduty' && (
                    <Field
                        {...text('routing_key')}
                        label={t('notifications.form.routingKey')}
                        hint={t('notifications.form.routingKeyHint')}
                        className="font-mono"
                        autoComplete="off"
                    />
                )}

                {data.kind === 'telegram' && (
                    <div className="grid gap-4 sm:grid-cols-2">
                        <Field
                            {...text('bot_token')}
                            label={t('notifications.form.botToken')}
                            hint={t('notifications.form.botTokenHint')}
                            className="font-mono"
                            autoComplete="off"
                        />
                        <Field
                            {...text('chat_id')}
                            label={t('notifications.form.chatId')}
                            hint={t('notifications.form.chatIdHint')}
                            className="font-mono"
                        />
                    </div>
                )}

                {data.kind === 'webhook' && (
                    <Field
                        {...text('url')}
                        type="url"
                        label={t('notifications.form.url')}
                        hint={t('notifications.form.urlHint')}
                        placeholder="https://example.com/hooks/uptime"
                        className="font-mono"
                    />
                )}

                <div className="flex items-center gap-2">
                    <Checkbox
                        id="enabled"
                        checked={data.enabled}
                        onCheckedChange={(checked) => form.setData('enabled', checked === true)}
                    />
                    <Label htmlFor="enabled" className="font-normal">
                        {t('notifications.form.enabled')}
                    </Label>
                </div>
            </Section>

            <div className="flex items-center justify-end gap-2">
                <Button variant="ghost" asChild>
                    <Link href="/notifications">{t('notifications.cancel')}</Link>
                </Button>
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                </Button>
            </div>
        </form>
    );
}
