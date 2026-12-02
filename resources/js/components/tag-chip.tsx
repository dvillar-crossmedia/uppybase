import type { ReactNode } from 'react';

import { cn } from '@/lib/utils';
import type { Tag, TagColor } from '@/types/tags';

export const tagChipColors: Record<TagColor, string> = {
    slate: 'bg-tag-slate/15 text-tag-slate',
    blue: 'bg-tag-blue/15 text-tag-blue',
    cyan: 'bg-tag-cyan/15 text-tag-cyan',
    indigo: 'bg-tag-indigo/15 text-tag-indigo',
    pink: 'bg-tag-pink/15 text-tag-pink',
    orange: 'bg-tag-orange/15 text-tag-orange',
};

export const tagTextColors: Record<TagColor, string> = {
    slate: 'text-tag-slate',
    blue: 'text-tag-blue',
    cyan: 'text-tag-cyan',
    indigo: 'text-tag-indigo',
    pink: 'text-tag-pink',
    orange: 'text-tag-orange',
};

export function TagChip({ color, className, children }: { color: TagColor; className?: string; children: ReactNode }) {
    return (
        <span
            className={cn(
                'inline-flex h-5 max-w-40 items-center gap-1 rounded-full px-2 text-[11px] leading-none font-medium',
                tagChipColors[color],
                className,
            )}
        >
            {children}
        </span>
    );
}

export function TagList({ tags, className }: { tags: Tag[]; className?: string }) {
    if (tags.length === 0) {
        return null;
    }

    return (
        <ul className={cn('flex flex-wrap items-center gap-1', className)}>
            {tags.map((tag) => (
                <li key={tag.id} className="flex">
                    <TagChip color={tag.color}>
                        <span className="truncate">{tag.name}</span>
                    </TagChip>
                </li>
            ))}
        </ul>
    );
}
