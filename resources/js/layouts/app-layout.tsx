import { Link, router, usePage } from '@inertiajs/react';
import { KeyRound, LogOut } from 'lucide-react';
import type { ReactNode } from 'react';

import { CommandPalette } from '@/components/command-palette';
import { Wordmark } from '@/components/logo';
import { ThemeToggle } from '@/components/theme-toggle';
import { Toaster } from '@/components/toaster';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { SharedProps } from '@/types';

const navigation = [
    { href: '/', label: t('nav.monitors'), section: '/monitors' },
    { href: '/status-pages', label: t('nav.statusPages'), section: '/status-pages' },
    { href: '/notifications', label: t('nav.notifications'), section: '/notifications' },
];

export function AppLayout({ children }: { children: ReactNode }) {
    const { url } = usePage();

    return (
        <div className="min-h-screen">
            <header className="sticky top-0 z-10 border-b bg-background/80 backdrop-blur [view-transition-name:app-header]">
                <div className="mx-auto flex h-14 max-w-6xl items-center gap-6 px-6">
                    <Link href="/" aria-label="uppybase">
                        <Wordmark live />
                    </Link>

                    <nav className="flex items-center gap-1">
                        {navigation.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                aria-current={isCurrent(url, item) ? 'page' : undefined}
                                className={cn(
                                    'rounded-md px-3 py-1.5 text-sm font-medium text-muted-foreground transition-colors hover:text-foreground',
                                    isCurrent(url, item) && 'bg-accent text-foreground',
                                )}
                            >
                                {item.label}
                            </Link>
                        ))}
                    </nav>

                    <div className="ml-auto flex items-center gap-1">
                        <CommandPalette />
                        <ThemeToggle />
                        <AccountMenu />
                    </div>
                </div>
            </header>

            <main className="mx-auto max-w-6xl px-6 py-8">{children}</main>
            <Toaster />
        </div>
    );
}

function isCurrent(url: string, item: { href: string; section: string }) {
    return url === item.href || url.startsWith(item.section);
}

function AccountMenu() {
    const { user } = usePage<SharedProps>().props.auth;

    if (!user) {
        return null;
    }

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button variant="ghost" size="icon-sm" aria-label={t('nav.account')}>
                    <span className="flex size-6 items-center justify-center rounded-full bg-brand-soft text-xs font-semibold text-brand">
                        {user.name.charAt(0).toUpperCase()}
                    </span>
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="min-w-52">
                <DropdownMenuLabel className="grid gap-0.5">
                    <span>{user.name}</span>
                    <span className="font-mono text-xs font-normal text-muted-foreground">{user.email}</span>
                </DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuItem onSelect={() => router.visit('/api-keys')}>
                    <KeyRound /> {t('nav.apiKeys')}
                </DropdownMenuItem>
                <DropdownMenuItem onSelect={() => router.post('/logout')}>
                    <LogOut /> {t('nav.logout')}
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
