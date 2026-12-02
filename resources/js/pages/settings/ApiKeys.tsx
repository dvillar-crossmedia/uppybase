import { Link, router, useForm } from '@inertiajs/react';
import { BookOpen, KeyRound, Plus } from 'lucide-react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { CopyField } from '@/components/copy-field';
import { Field } from '@/components/field';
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
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import { AppLayout } from '@/layouts/app-layout';
import { SettingsLayout } from '@/layouts/settings-layout';
import { formatRelative } from '@/lib/format';
import { t } from '@/lib/i18n';
import type { ApiKey } from '@/types';

interface NewKey {
    name: string;
    token: string;
}

export default function ApiKeys({ keys }: { keys: ApiKey[] }) {
    return (
        <SettingsLayout title={t('apiKeys.title')} description={t('apiKeys.description')} action={<NewKeyDialog />}>
            {keys.length === 0 ? (
                <div className="flex flex-col items-center gap-3 rounded-xl border border-dashed px-6 py-16 text-center">
                    <span className="flex size-10 items-center justify-center rounded-full bg-brand-soft text-brand">
                        <KeyRound className="size-5" />
                    </span>
                    <p className="text-sm text-muted-foreground">{t('apiKeys.empty')}</p>
                </div>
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
            <Link
                href="/settings/api-reference"
                className="inline-flex w-fit items-center gap-1.5 text-sm text-muted-foreground underline-offset-4 hover:text-foreground hover:underline"
            >
                <BookOpen className="size-4" /> {t('apiKeys.referenceLink')}
            </Link>
        </SettingsLayout>
    );
}

ApiKeys.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function NewKeyDialog() {
    const [open, setOpen] = useState(false);
    const [created, setCreated] = useState<NewKey | null>(null);
    const form = useForm({ name: '' });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.post('/settings/api-keys', {
            preserveScroll: true,
            // The token only exists in this response, so the dialog stays open to show it.
            onSuccess: (page) => setCreated((page.flash as { apiKey?: NewKey }).apiKey ?? null),
        });
    }

    function toggle(next: boolean) {
        setOpen(next);

        if (!next) {
            setCreated(null);
            form.reset();
            form.clearErrors();
        }
    }

    return (
        <Dialog open={open} onOpenChange={toggle}>
            <DialogTrigger asChild>
                <Button size="sm">
                    <Plus /> {t('apiKeys.new')}
                </Button>
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{t('apiKeys.createTitle')}</DialogTitle>
                    <DialogDescription>
                        {created ? t('apiKeys.created', { name: created.name }) : t('apiKeys.createDescription')}
                    </DialogDescription>
                </DialogHeader>

                {created ? (
                    <>
                        <CopyField value={created.token} />
                        <div className="grid gap-2">
                            <span className="text-xs font-medium tracking-wide text-subtle uppercase">
                                {t('apiKeys.example')}
                            </span>
                            <CopyField
                                multiline
                                label={t('apiKeys.copyExample')}
                                value={`curl ${window.location.origin}/api/v1/monitors \\\n  -H "Authorization: Bearer ${created.token}"`}
                            />
                        </div>
                        <DialogFooter>
                            <DialogClose asChild>
                                <Button>{t('settings.done')}</Button>
                            </DialogClose>
                        </DialogFooter>
                    </>
                ) : (
                    <form onSubmit={submit} className="grid gap-5">
                        <Field
                            name="name"
                            label={t('apiKeys.name')}
                            placeholder={t('apiKeys.namePlaceholder')}
                            value={form.data.name}
                            error={form.errors.name}
                            onChange={(event) => form.setData('name', event.target.value)}
                            autoFocus
                            required
                        />
                        <DialogFooter>
                            <DialogClose asChild>
                                <Button type="button" variant="ghost">
                                    {t('apiKeys.cancel')}
                                </Button>
                            </DialogClose>
                            <Button type="submit" disabled={form.processing}>
                                {t('apiKeys.create')}
                            </Button>
                        </DialogFooter>
                    </form>
                )}
            </DialogContent>
        </Dialog>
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
                    <AlertDialogAction onClick={() => router.delete(`/settings/api-keys/${apiKey.id}`)}>
                        {t('apiKeys.confirm')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
