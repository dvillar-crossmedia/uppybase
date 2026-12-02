import { Form, Head, router, usePage } from '@inertiajs/react';
import { Check, Copy, KeyRound } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { Field } from '@/components/field';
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
import { formatRelative } from '@/lib/format';
import { t } from '@/lib/i18n';
import type { ApiKey } from '@/types';

interface NewKey {
    name: string;
    token: string;
}

export default function Index({ keys }: { keys: ApiKey[] }) {
    const created = (usePage().flash as { apiKey?: NewKey } | undefined)?.apiKey;

    return (
        <div className="mx-auto max-w-2xl">
            <Head title={t('apiKeys.title')} />

            <h1 className="text-2xl font-semibold tracking-tight">{t('apiKeys.title')}</h1>
            <p className="mt-1 text-sm text-muted-foreground">{t('apiKeys.description')}</p>

            <div className="mt-6 grid gap-6">
                {created && <NewKeyPanel created={created} />}

                <Section title={t('apiKeys.create')}>
                    <Form action="/api-keys" method="post" resetOnSuccess className="flex items-start gap-2">
                        {({ errors, processing }) => (
                            <>
                                <div className="flex-1">
                                    <Field
                                        name="name"
                                        label={t('apiKeys.name')}
                                        placeholder={t('apiKeys.namePlaceholder')}
                                        error={errors.name}
                                        required
                                    />
                                </div>
                                <Button type="submit" disabled={processing} className="mt-[1.4rem]">
                                    {t('apiKeys.create')}
                                </Button>
                            </>
                        )}
                    </Form>
                </Section>

                {keys.length === 0 ? (
                    <p className="text-sm text-muted-foreground">{t('apiKeys.empty')}</p>
                ) : (
                    <ul className="divide-y rounded-xl border bg-card">
                        {keys.map((key) => (
                            <li key={key.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                                <span className="flex size-9 items-center justify-center rounded-lg bg-surface-raised text-muted-foreground">
                                    <KeyRound className="size-4" />
                                </span>
                                <div className="min-w-0 flex-1">
                                    <div className="truncate font-medium">{key.name}</div>
                                    <div className="flex flex-wrap gap-x-3 font-mono text-xs text-muted-foreground">
                                        <span>{key.token_prefix}…</span>
                                        <span className="text-subtle">
                                            {key.last_used_at
                                                ? t('apiKeys.lastUsed', { time: formatRelative(key.last_used_at) })
                                                : t('apiKeys.neverUsed')}
                                        </span>
                                    </div>
                                </div>
                                <DeleteKey apiKey={key} />
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </div>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function NewKeyPanel({ created }: { created: NewKey }) {
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(created.token);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    return (
        <section className="grid gap-4 rounded-xl border border-status-up/40 bg-status-up/10 p-5">
            <p className="text-sm font-medium">{t('apiKeys.created', { name: created.name })}</p>
            <div className="flex items-center gap-2">
                <code className="min-w-0 flex-1 truncate rounded-md border bg-background px-3 py-2 font-mono text-sm">
                    {created.token}
                </code>
                <Button variant="outline" onClick={() => void copy()}>
                    {copied ? <Check /> : <Copy />}
                    {t(copied ? 'apiKeys.copied' : 'apiKeys.copy')}
                </Button>
            </div>
            <div className="grid gap-1">
                <span className="text-xs font-medium tracking-wide text-subtle uppercase">{t('apiKeys.example')}</span>
                <code className="overflow-x-auto rounded-md border bg-background px-3 py-2 font-mono text-xs whitespace-pre">
                    {`curl -H "Authorization: Bearer ${created.token}" \\\n  ${window.location.origin}/api/v1/monitors`}
                </code>
            </div>
        </section>
    );
}

function DeleteKey({ apiKey }: { apiKey: ApiKey }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('apiKeys.delete')}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('apiKeys.confirmTitle', { name: apiKey.name })}</AlertDialogTitle>
                    <AlertDialogDescription>{t('apiKeys.confirmDescription')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('apiKeys.cancel')}</AlertDialogCancel>
                    <AlertDialogAction onClick={() => router.delete(`/api-keys/${apiKey.id}`)}>
                        {t('apiKeys.confirm')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
