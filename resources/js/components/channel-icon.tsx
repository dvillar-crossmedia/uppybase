import { Hash, Mail, MessageCircle, Send, Webhook, type LucideIcon } from 'lucide-react';

import type { ChannelKind } from '@/types';

export const channelIcons: Record<ChannelKind, LucideIcon> = {
    email: Mail,
    slack: Hash,
    discord: MessageCircle,
    telegram: Send,
    webhook: Webhook,
};

export const channelKinds: ChannelKind[] = ['slack', 'discord', 'telegram', 'email', 'webhook'];
