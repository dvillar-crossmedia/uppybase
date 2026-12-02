import { Checkbox } from '@/components/ui/checkbox';
import { t } from '@/lib/i18n';
import type { MonitorOption } from '@/types';

interface Props {
    monitors: MonitorOption[];
    selected: string[];
    onChange: (selected: string[]) => void;
}

/** Monitors to tick one by one; once groups exist, each group can also be ticked or cleared at once. */
export function MonitorChecklist({ monitors, selected, onChange }: Props) {
    const groups = [...new Set(monitors.flatMap((monitor) => monitor.group ?? []))].sort((a, b) =>
        a.localeCompare(b, undefined, { sensitivity: 'base' }),
    );

    function toggle(ids: string[], checked: boolean) {
        onChange(
            checked
                ? [...selected, ...ids.filter((id) => !selected.includes(id))]
                : selected.filter((id) => !ids.includes(id)),
        );
    }

    if (groups.length === 0) {
        return <Options monitors={monitors} selected={selected} onToggle={toggle} />;
    }

    const runs = [
        ...groups.map((name) => ({ name, members: monitors.filter((monitor) => monitor.group === name) })),
        { name: null, members: monitors.filter((monitor) => monitor.group === null) },
    ].filter(({ members }) => members.length > 0);

    return (
        <div className="grid gap-4">
            {runs.map(({ name, members }) => {
                const ids = members.map((monitor) => monitor.id);
                const isAllSelected = ids.every((id) => selected.includes(id));
                const label = name ?? t('monitors.checklist.ungrouped');

                return (
                    <div key={name ?? ''} role="group" aria-label={label} className="grid gap-1">
                        <div className="flex items-center justify-between gap-3 px-2">
                            <span className="truncate text-xs font-medium tracking-wide text-subtle uppercase">
                                {label}
                            </span>
                            {name !== null && (
                                <button
                                    type="button"
                                    onClick={() => toggle(ids, !isAllSelected)}
                                    aria-label={t(
                                        isAllSelected
                                            ? 'monitors.checklist.clearGroupLabel'
                                            : 'monitors.checklist.selectGroupLabel',
                                        { name },
                                    )}
                                    className="shrink-0 rounded-sm text-xs font-medium text-brand outline-none hover:underline focus-visible:ring-[3px] focus-visible:ring-ring/50"
                                >
                                    {t(
                                        isAllSelected
                                            ? 'monitors.checklist.clearGroup'
                                            : 'monitors.checklist.selectGroup',
                                    )}
                                </button>
                            )}
                        </div>
                        <Options monitors={members} selected={selected} onToggle={toggle} />
                    </div>
                );
            })}
        </div>
    );
}

function Options({
    monitors,
    selected,
    onToggle,
}: {
    monitors: MonitorOption[];
    selected: string[];
    onToggle: (ids: string[], checked: boolean) => void;
}) {
    return (
        <ul className="grid gap-1">
            {monitors.map((monitor) => (
                <li key={monitor.id}>
                    <label className="flex cursor-pointer items-center gap-3 rounded-md px-2 py-2 hover:bg-accent">
                        <Checkbox
                            checked={selected.includes(monitor.id)}
                            onCheckedChange={(checked) => onToggle([monitor.id], checked === true)}
                        />
                        <span className="text-sm font-medium">{monitor.name}</span>
                        <span className="font-mono text-xs text-subtle">{t(`monitors.kind.${monitor.kind}`)}</span>
                    </label>
                </li>
            ))}
        </ul>
    );
}
