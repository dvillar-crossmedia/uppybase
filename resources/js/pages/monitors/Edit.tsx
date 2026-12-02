import { router } from '@inertiajs/react';
import { Check, Copy } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { MonitorForm } from '@/components/monitor-form';
import { Section } from '@/components/section';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { AppLayout } from '@/layouts/app-layout';
import { FormPage } from '@/layouts/form-page';
import { t } from '@/lib/i18n';
import type { Channel, MonitorEnvironment, MonitorFormData, MonitorGroup } from '@/types';
import type { Tag } from '@/types/tags';

interface Props {
    monitor: MonitorFormData & { id: string };
    paused: boolean;
    pushUrl: string | null;
    tagOptions: Tag[];
    groupOptions: MonitorGroup[];
    environmentOptions: MonitorEnvironment[];
    channels: Channel[];
}

export default function Edit({
    monitor,
    paused,
    pushUrl,
    tagOptions,
    groupOptions,
    environmentOptions,
    channels,
}: Props) {
    return (
        <FormPage title={t('monitors.edit.title')}>
            <div className="grid gap-6">
                {pushUrl && <PushUrl url={pushUrl} />}

                <MonitorForm
                    key={monitor.id}
                    monitor={monitor}
                    tagOptions={tagOptions}
                    groupOptions={groupOptions}
                    environmentOptions={environmentOptions}
                    channels={channels}
                    submitLabel={t('monitors.edit.submit')}
                />

                <section className="divide-y rounded-xl border bg-card">
                    <Action
                        title={t(paused ? 'monitors.danger.resume' : 'monitors.danger.pause')}
                        description={t(
                            paused ? 'monitors.danger.resumeDescription' : 'monitors.danger.pauseDescription',
                        )}
                    >
                        <Button
                            variant="outline"
                            onClick={() =>
                                router.visit(`/monitors/${monitor.id}/pause`, {
                                    method: paused ? 'delete' : 'post',
                                    preserveScroll: true,
                                })
                            }
                        >
                            {t(paused ? 'monitors.danger.resume' : 'monitors.danger.pause')}
                        </Button>
                    </Action>
                    <Action title={t('monitors.danger.delete')} description={t('monitors.danger.deleteDescription')}>
                        <AlertDialog>
                            <AlertDialogTrigger asChild>
                                <Button variant="destructive">{t('monitors.danger.delete')}</Button>
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>
                                        {t('monitors.danger.confirmTitle', { name: monitor.name })}
                                    </AlertDialogTitle>
                                    <AlertDialogDescription>
                                        {t('monitors.danger.confirmDescription')}
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>{t('monitors.cancel')}</AlertDialogCancel>
                                    <AlertDialogAction onClick={() => router.delete(`/monitors/${monitor.id}`)}>
                                        {t('monitors.danger.confirm')}
                                    </AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                    </Action>
                </section>
            </div>
        </FormPage>
    );
}

Edit.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function PushUrl({ url }: { url: string }) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(url);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    return (
        <Section title={t('monitors.push.title')} description={t('monitors.push.description')}>
            <div className="flex items-center gap-2">
                <code className="min-w-0 flex-1 truncate rounded-md border bg-background px-3 py-2 font-mono text-sm">
                    {url}
                </code>
                <Button variant="outline" onClick={() => void copy()}>
                    {copied ? <Check /> : <Copy />}
                    {t(copied ? 'monitors.push.copied' : 'monitors.push.copy')}
                </Button>
            </div>
        </Section>
    );
}

function Action({ title, description, children }: { title: string; description: string; children: ReactNode }) {
    return (
        <div className="flex flex-wrap items-center justify-between gap-4 p-5">
            <div className="grid gap-1">
                <h2 className="text-sm font-semibold">{title}</h2>
                <p className="text-sm text-muted-foreground">{description}</p>
            </div>
            {children}
        </div>
    );
}
