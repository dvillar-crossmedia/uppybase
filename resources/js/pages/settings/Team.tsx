import { router, useForm, usePage } from '@inertiajs/react';
import { UserPlus } from 'lucide-react';
import { useState, type FormEvent, type ReactNode } from 'react';

import { CopyField } from '@/components/copy-field';
import { Field } from '@/components/field';
import { Segmented } from '@/components/segmented';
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
import { Label } from '@/components/ui/label';
import { AppLayout } from '@/layouts/app-layout';
import { SettingsLayout } from '@/layouts/settings-layout';
import { formatRelative } from '@/lib/format';
import { t } from '@/lib/i18n';
import type { AuthUser, Invitation, Role, SharedProps } from '@/types';

interface Props {
    users: AuthUser[];
    invitations: Invitation[];
}

interface NewInvitation {
    email: string;
    url: string;
}

const roles = (['admin', 'viewer'] as const).map((value) => ({ value, label: t(`users.role.${value}`) }));

export default function Team({ users, invitations }: Props) {
    const page = usePage<SharedProps>();
    const current = page.props.auth.user;

    return (
        <SettingsLayout title={t('users.title')} description={t('users.description')} action={<InviteDialog />}>
            <ul className="divide-y rounded-xl border bg-card">
                {users.map((user) => (
                    <li key={user.id} className="flex flex-wrap items-center gap-4 px-5 py-4">
                        <span className="flex size-9 items-center justify-center rounded-full bg-brand-soft text-sm font-semibold text-brand">
                            {user.name.charAt(0).toUpperCase()}
                        </span>
                        <div className="min-w-0 flex-1">
                            <div className="flex items-center gap-2">
                                <span className="truncate font-medium">{user.name}</span>
                                {user.id === current?.id && (
                                    <span className="rounded-full border px-1.5 text-[11px] text-muted-foreground">
                                        {t('users.you')}
                                    </span>
                                )}
                                {user.two_factor_confirmed_at && (
                                    <span className="rounded-full border border-status-up/40 px-1.5 text-[11px] text-status-up">
                                        {t('security.reset.badge')}
                                    </span>
                                )}
                            </div>
                            <div className="truncate font-mono text-xs text-muted-foreground">{user.email}</div>
                        </div>
                        <Segmented<Role>
                            label={t('users.role.label')}
                            value={user.role}
                            options={roles}
                            onChange={(role) =>
                                role !== user.role &&
                                router.put(`/settings/team/${user.id}`, { role }, { preserveScroll: true })
                            }
                        />
                        {user.id !== current?.id && user.two_factor_confirmed_at && <ResetTwoFactor user={user} />}
                        {user.id !== current?.id && <RemoveUser user={user} />}
                    </li>
                ))}
            </ul>
            {page.props.errors?.role && <p className="text-sm text-destructive">{page.props.errors.role}</p>}

            {invitations.length > 0 && (
                <section>
                    <h2 className="text-sm font-semibold">{t('users.invitations.title')}</h2>
                    <ul className="mt-3 divide-y rounded-xl border bg-card">
                        {invitations.map((invitation) => (
                            <li key={invitation.id} className="flex flex-wrap items-center gap-4 px-5 py-3 text-sm">
                                <span className="min-w-0 flex-1 truncate font-mono">{invitation.email}</span>
                                <span className="text-muted-foreground">{t(`users.role.${invitation.role}`)}</span>
                                <span className="text-subtle">
                                    {t('users.invitations.expires', { time: formatRelative(invitation.expires_at) })}
                                </span>
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onClick={() =>
                                        router.post(
                                            `/settings/invitations/${invitation.id}/resend`,
                                            {},
                                            { preserveScroll: true },
                                        )
                                    }
                                >
                                    {t('users.invitations.resend')}
                                </Button>
                                <Button
                                    variant="outline"
                                    size="sm"
                                    onClick={() =>
                                        router.delete(`/settings/invitations/${invitation.id}`, {
                                            preserveScroll: true,
                                        })
                                    }
                                >
                                    {t('users.invitations.revoke')}
                                </Button>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </SettingsLayout>
    );
}

Team.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function InviteDialog() {
    const [open, setOpen] = useState(false);
    const [created, setCreated] = useState<NewInvitation | null>(null);
    const form = useForm<{ email: string; role: Role }>({ email: '', role: 'viewer' });

    function submit(event: FormEvent) {
        event.preventDefault();

        form.post('/settings/invitations', {
            preserveScroll: true,
            // The link only exists in this response, so the dialog stays open to show it.
            onSuccess: (page) => setCreated((page.flash as { invitation?: NewInvitation }).invitation ?? null),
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
                    <UserPlus /> {t('users.invite.open')}
                </Button>
            </DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{t('users.invite.title')}</DialogTitle>
                    <DialogDescription>
                        {created ? t('users.invite.created', { email: created.email }) : t('users.invite.description')}
                    </DialogDescription>
                </DialogHeader>

                {created ? (
                    <>
                        <CopyField value={created.url} />
                        <DialogFooter>
                            <DialogClose asChild>
                                <Button>{t('settings.done')}</Button>
                            </DialogClose>
                        </DialogFooter>
                    </>
                ) : (
                    <form onSubmit={submit} className="grid gap-5">
                        <Field
                            name="email"
                            type="email"
                            label={t('users.invite.email')}
                            value={form.data.email}
                            error={form.errors.email}
                            onChange={(event) => form.setData('email', event.target.value)}
                            autoFocus
                            required
                        />
                        <div className="grid gap-2">
                            <Label>{t('users.role.label')}</Label>
                            <div>
                                <Segmented<Role>
                                    label={t('users.role.label')}
                                    value={form.data.role}
                                    options={roles}
                                    onChange={(role) => form.setData('role', role)}
                                />
                            </div>
                        </div>
                        <DialogFooter>
                            <DialogClose asChild>
                                <Button type="button" variant="ghost">
                                    {t('users.cancel')}
                                </Button>
                            </DialogClose>
                            <Button type="submit" disabled={form.processing}>
                                {t('users.invite.submit')}
                            </Button>
                        </DialogFooter>
                    </form>
                )}
            </DialogContent>
        </Dialog>
    );
}

function ResetTwoFactor({ user }: { user: AuthUser }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('security.reset.open')}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('security.reset.title', { name: user.name })}</AlertDialogTitle>
                    <AlertDialogDescription>{t('security.reset.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('security.reset.cancel')}</AlertDialogCancel>
                    <AlertDialogAction
                        onClick={() => router.delete(`/settings/team/${user.id}/two-factor`, { preserveScroll: true })}
                    >
                        {t('security.reset.confirm')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}

function RemoveUser({ user }: { user: AuthUser }) {
    return (
        <AlertDialog>
            <AlertDialogTrigger asChild>
                <Button variant="outline" size="sm">
                    {t('users.remove')}
                </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>{t('users.confirmTitle', { name: user.name })}</AlertDialogTitle>
                    <AlertDialogDescription>{t('users.confirmDescription')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>{t('users.cancel')}</AlertDialogCancel>
                    <AlertDialogAction onClick={() => router.delete(`/settings/team/${user.id}`)}>
                        {t('users.confirm')}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    );
}
