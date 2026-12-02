import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/** Where a monitor runs, deliberately plain so it never reads as a tag or a status. */
export function EnvironmentLabel({ name, className }: { name: string; className?: string }) {
    return (
        <span
            className={cn(
                'inline-flex h-5 max-w-28 min-w-0 items-center rounded-sm bg-surface-raised px-1.5 font-mono text-[10px] font-medium tracking-wide text-muted-foreground uppercase',
                className,
            )}
        >
            <span className="sr-only">{t('monitors.environment.label')}: </span>
            <span className="truncate">{name}</span>
        </span>
    );
}

const presets = [
    t('monitors.environment.presets.production'),
    t('monitors.environment.presets.staging'),
    t('monitors.environment.presets.development'),
    t('monitors.environment.presets.testing'),
];

/** The presets first, in their usual order and as stored if already used, then every other name in use. */
export function environmentSuggestions(names: string[]): string[] {
    const stored = (preset: string) => names.find((name) => name.toLowerCase() === preset.toLowerCase()) ?? preset;
    const others = names.filter((name) => !presets.some((preset) => preset.toLowerCase() === name.toLowerCase()));

    return [...presets.map(stored), ...others];
}
