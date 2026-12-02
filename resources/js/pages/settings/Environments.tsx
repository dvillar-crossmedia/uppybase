import { Link, router, useForm } from '@inertiajs/react';
import { Layers } from 'lucide-react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { Field } from '@/components/field';
import { filterHref } from '@/components/monitor-filters';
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
import { t } from '@/lib/i18n';
import type { MonitorEnvironment } from '@/types';

interface EnvironmentSummary extends MonitorEnvironment {
    monitors_count: number;
}

const MAX_LENGTH = 32;

/** Environments are added by picking one for a monitor, so this page only renames and removes them. */
export default function Environments({ environments }: { environments: EnvironmentSummary[] }) {
    return (
        <SettingsLayout title={t('environments.title')} description={t('environments.description')}>
            {environments.length === 0 ? (
                <div className="flex flex-col items-center gap-3 rounded-xl border border-dashed px-6 py-16 text-center">
                    <span className="flex size-10 items-center justify-center rounded-full bg-brand-soft text-brand">
                        <Layers className="size-5" />
                    </span>
                    <div className="grid gap-1">
                        <p className="text-sm font-medium">{t('environments.empty.title')}</p>
                        <p className="max-w-sm text-sm text-muted-foreground">{t('environments.empty.description')}</p>
                    </div>
                </div>
            ) : (
                <ul className="divide-y rounded-xl border bg-card">
                    {environments.map((environment) => (
                        <li key={environment.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                            <div className="flex min-w-0 flex-1 items-center gap-2.5">
                                <Layers className="size-4 shrink-0 text-muted-foreground" />
                                <span className="truncate text-sm font-medium">{environment.name}</span>
                            </div>
                            <MonitorCount environment={environment} />
                            <RenameDialog environment={environment} />
                            <DeleteEnvironment environment={environment} />
                        </li>
                    ))}
                </ul>
            )}
        </SettingsLayout>
    );
}

Environments.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function MonitorCount({ environment }: { environment: EnvironmentSummary }) {
    if (environment.monitors_count === 0) {
        return <span className="text-sm text-subtle">{t('environments.count.none')}</span>;
    }

    return (
        <Link
            href={filterHref({ environment: environment.name })}
            aria-label={t('environments.count.show', { name: environment.name })}
            className="rounded-sm text-sm text-muted-foreground tabular-nums underline-offset-4 outline-none hover:text-foreground hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
            {environment.monitors_count === 1
                ? t('environments.count.one')
                : t('environments.count.other', { count: environment.monitors_count })}
        </Link>
    );
}

function RenameDialog({ environment }: { environment: EnvironmentSummary }) {
    const [open, setOpen] = useState(false);
    const form = useForm<{ name: string }>({ name: environment.name });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.put(`/settings/environments/${environment.id}`, {
            preserveScroll: true,
            onSuccess: () => toggle(false),
        });
    }

    function toggle(next: boolean) {
        setOpen(next);
        form.clearErrors();

        // A rename starts from the environment as it is now, which may have changed since the page first loaded...
        form.setData({ name: environment.name });
    }

    return (
        <Dialog open={open} onOpenChange={toggle}>
            <DialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('environments.edit')}
                </Button>
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{t('environments.form.title')}</DialogTitle>
                    <DialogDescription>{t('environments.form.description')}</DialogDescription>
                </DialogHeader>

                <form onSubmit={submit} className="grid gap-5">
                    <Field
                        name="name"
                        label={t('environments.form.name')}
                        value={form.data.name}
                        error={form.errors.name}
                        maxLength={MAX_LENGTH}
                        onChange={(event) => form.setData('name', event.target.value)}
                        autoFocus
                        required
                    />
                    <DialogFooter>
                        <DialogClose asChild>
                            <Button type="button" variant="ghost">
                                {t('environments.cancel')}
                            </Button>
                        </DialogClose>
                        <Button type="submit" disabled={form.processing}>
                            {t('environments.form.save')}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}

function DeleteEnvironment({ environment }: { environment: EnvironmentSummary }) {
    const count = environment.monitors_count;
    const description =
        count === 0
            ? t('environments.confirm.none')
            : count === 1
              ? t('environments.confirm.one')
              : t('environments.confirm.other', { count });

    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('environments.delete')}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('environments.confirm.title', { name: environment.name })}</AlertDialogTitle>
                    <AlertDialogDescription>{description}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('environments.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        onClick={() =>
                            router.delete(`/settings/environments/${environment.id}`, { preserveScroll: true })
                        }
                    >
                        {t('environments.confirm.submit')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
