import { BellRing, Hash, Mail, MessageCircle, Send, Siren, Users, Webhook, type LucideIcon } from 'lucide-react';

import type { ChannelKind } from '@/types';

export const channelIcons: Record<ChannelKind, LucideIcon> = {
    email: Mail,
    slack: Hash,
    discord: MessageCircle,
    telegram: Send,
    teams: Users,
    ntfy: BellRing,
    pagerduty: Siren,
    webhook: Webhook,
};

export const channelKinds: ChannelKind[] = [
    'slack',
    'teams',
    'discord',
    'telegram',
    'email',
    'ntfy',
    'pagerduty',
    'webhook',
];
