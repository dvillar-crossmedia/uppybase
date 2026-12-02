import { Link } from '@inertiajs/react';
import { BellOff } from 'lucide-react';

import { channelIcons } from '@/components/channel-icon';
import { Segmented } from '@/components/segmented';
import { Checkbox } from '@/components/ui/checkbox';
import { t } from '@/lib/i18n';
import type { Channel } from '@/types';

type Scope = 'all' | 'selected';

interface Props {
    channels: Channel[];
    all: boolean;
    selected: string[];
    onChange: (all: boolean, selected: string[]) => void;
}

export function AlertChannelPicker({ channels, all, selected, onChange }: Props) {
    if (channels.length === 0) {
        return (
            <p className="text-sm text-muted-foreground">
                {t('monitors.alerts.noChannels')}{' '}
                <Link href="/notifications/create" className="text-brand hover:underline">
                    {t('monitors.alerts.createChannel')}
                </Link>
            </p>
        );
    }

    const scopes: { value: Scope; label: string }[] = [
        { value: 'all', label: t('monitors.alerts.all') },
        { value: 'selected', label: t('monitors.alerts.selected') },
    ];

    function toggle(id: string, checked: boolean) {
        onChange(false, checked ? [...selected, id] : selected.filter((existing) => existing !== id));
    }

    return (
        <div className="grid gap-3">
            <div>
                <Segmented<Scope>
                    label={t('monitors.alerts.scope')}
                    value={all ? 'all' : 'selected'}
                    options={scopes}
                    onChange={(scope) => onChange(scope === 'all', selected)}
                />
            </div>

            {all ? (
                <p className="text-sm text-muted-foreground">{t('monitors.alerts.allHint')}</p>
            ) : (
                <>
                    <ul className="grid gap-1">
                        {channels.map((channel) => {
                            const Icon = channelIcons[channel.kind];

                            return (
                                <li key={channel.id}>
                                    <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent">
                                        <Checkbox
                                            checked={selected.includes(channel.id)}
                                            onCheckedChange={(checked) => toggle(channel.id, checked === true)}
                                        />
                                        <Icon className="size-4 text-muted-foreground" />
                                        <span className="text-sm font-medium">{channel.name}</span>
                                        {!channel.enabled && (
                                            <span className="rounded-full border px-1.5 text-[11px] text-muted-foreground">
                                                {t('monitors.alerts.disabled')}
                                            </span>
                                        )}
                                    </label>
                                </li>
                            );
                        })}
                    </ul>
                    {!channels.some((channel) => channel.enabled && selected.includes(channel.id)) && (
                        <p
                            role="status"
                            className="flex items-center gap-2 rounded-md border border-dashed px-3 py-2 text-sm text-muted-foreground"
                        >
                            <BellOff className="size-4 shrink-0" />
                            {t('monitors.alerts.none')}
                        </p>
                    )}
                </>
            )}
        </div>
    );
}
