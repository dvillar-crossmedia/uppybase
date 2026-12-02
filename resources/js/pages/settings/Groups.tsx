import { Link, router, useForm } from '@inertiajs/react';
import { FolderClosed, Plus } from 'lucide-react';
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
import type { MonitorGroup } from '@/types';

interface GroupSummary extends MonitorGroup {
    monitors_count: number;
}

const MAX_LENGTH = 64;

export default function Groups({ groups }: { groups: GroupSummary[] }) {
    return (
        <SettingsLayout
            title={t('groups.title')}
            description={t('groups.description')}
            action={
                <GroupDialog>
                    <Button size="sm">
                        <Plus /> {t('groups.new')}
                    </Button>
                </GroupDialog>
            }
        >
            {groups.length === 0 ? (
                <div className="flex flex-col items-center gap-3 rounded-xl border border-dashed px-6 py-16 text-center">
                    <span className="flex size-10 items-center justify-center rounded-full bg-brand-soft text-brand">
                        <FolderClosed className="size-5" />
                    </span>
                    <div className="grid gap-1">
                        <p className="text-sm font-medium">{t('groups.empty.title')}</p>
                        <p className="max-w-sm text-sm text-muted-foreground">{t('groups.empty.description')}</p>
                    </div>
                </div>
            ) : (
                <ul className="divide-y rounded-xl border bg-card">
                    {groups.map((group) => (
                        <li key={group.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                            <div className="flex min-w-0 flex-1 items-center gap-2.5">
                                <FolderClosed className="size-4 shrink-0 text-muted-foreground" />
                                <span className="truncate text-sm font-medium">{group.name}</span>
                            </div>
                            <MonitorCount group={group} />
                            <GroupDialog group={group}>
                                <Button variant="outline" size="sm">
                                    {t('groups.edit')}
                                </Button>
                            </GroupDialog>
                            <DeleteGroup group={group} />
                        </li>
                    ))}
                </ul>
            )}
        </SettingsLayout>
    );
}

Groups.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function MonitorCount({ group }: { group: GroupSummary }) {
    if (group.monitors_count === 0) {
        return <span className="text-sm text-subtle">{t('groups.count.none')}</span>;
    }

    return (
        <Link
            href={filterHref({ group: group.name })}
            aria-label={t('groups.count.show', { name: group.name })}
            className="rounded-sm text-sm text-muted-foreground tabular-nums underline-offset-4 outline-none hover:text-foreground hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
        >
            {group.monitors_count === 1
                ? t('groups.count.one')
                : t('groups.count.other', { count: group.monitors_count })}
        </Link>
    );
}

/** Creates a group, or renames the one given; the trigger is whatever button opens it. */
function GroupDialog({ group, children }: { group?: GroupSummary; children: ReactNode }) {
    const [open, setOpen] = useState(false);
    const form = useForm<{ name: string }>({ name: group?.name ?? '' });

    function submit(event: FormEvent) {
        event.preventDefault();

        const options = { preserveScroll: true, onSuccess: () => toggle(false) };

        if (group) {
            form.put(`/settings/groups/${group.id}`, options);
        } else {
            form.post('/settings/groups', options);
        }
    }

    function toggle(next: boolean) {
        setOpen(next);
        form.clearErrors();

        // A rename starts from the group as it is now, which may have changed since the page first loaded...
        form.setData({ name: group?.name ?? '' });
    }

    return (
        <Dialog open={open} onOpenChange={toggle}>
            <DialogTrigger asChild>{children}</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{group ? t('groups.form.editTitle') : t('groups.form.createTitle')}</DialogTitle>
                    <DialogDescription>
                        {group ? t('groups.form.editDescription') : t('groups.form.createDescription')}
                    </DialogDescription>
                </DialogHeader>

                <form onSubmit={submit} className="grid gap-5">
                    <Field
                        name="name"
                        label={t('groups.form.name')}
                        placeholder={t('groups.form.namePlaceholder')}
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
                                {t('groups.cancel')}
                            </Button>
                        </DialogClose>
                        <Button type="submit" disabled={form.processing}>
                            {group ? t('groups.form.save') : t('groups.form.create')}
                        </Button>
                    </DialogFooter>
                </form>
            </DialogContent>
        </Dialog>
    );
}

function DeleteGroup({ group }: { group: GroupSummary }) {
    const count = group.monitors_count;
    const description =
        count === 0
            ? t('groups.confirm.none')
            : count === 1
              ? t('groups.confirm.one')
              : t('groups.confirm.other', { count });

    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('groups.delete')}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('groups.confirm.title', { name: group.name })}</AlertDialogTitle>
                    <AlertDialogDescription>{description}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('groups.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        onClick={() => router.delete(`/settings/groups/${group.id}`, { preserveScroll: true })}
                    >
                        {t('groups.confirm.submit')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
