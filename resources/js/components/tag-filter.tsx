import { Link } from '@inertiajs/react';

import { tagChipColors, tagTextColors } from '@/components/tag-chip';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Tag } from '@/types/tags';

const pill =
    'inline-flex h-7 items-center gap-1.5 rounded-full border px-3 text-xs font-medium text-muted-foreground transition-colors outline-none hover:border-border-strong hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50';

/** Narrows the overview to one tag; the choice lives in the URL so reloads and polling keep it. */
export function TagFilter({ tags, active }: { tags: Tag[]; active: string | null }) {
    if (tags.length === 0) {
        return null;
    }

    const options: { name: string | null; tag?: Tag }[] = [
        { name: null },
        ...tags.map((tag) => ({ name: tag.name, tag })),
    ];

    return (
        <nav aria-label={t('monitors.tags.filter')} className="mt-4">
            <ul className="flex flex-wrap items-center gap-1.5">
                {options.map(({ name, tag }) => {
                    const isActive = name === active;

                    return (
                        <li key={name ?? ''}>
                            <Link
                                href={name === null ? '/' : `/?${new URLSearchParams({ tag: name }).toString()}`}
                                preserveScroll
                                aria-current={isActive ? 'page' : undefined}
                                className={cn(
                                    pill,
                                    isActive && 'border-transparent text-foreground',
                                    isActive && (tag ? tagChipColors[tag.color] : 'bg-brand-soft text-brand'),
                                )}
                            >
                                {tag && (
                                    <span
                                        aria-hidden
                                        className={cn('size-2 rounded-full bg-current', tagTextColors[tag.color])}
                                    />
                                )}
                                {name ?? t('monitors.tags.all')}
                            </Link>
                        </li>
                    );
                })}
            </ul>
        </nav>
    );
}
