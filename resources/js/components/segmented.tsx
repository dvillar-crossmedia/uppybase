import { cn } from '@/lib/utils';

interface Props<T extends string> {
    label: string;
    value: T | null | undefined;
    options: readonly { value: T; label: string }[];
    onChange: (value: T) => void;
}

export function Segmented<T extends string>({ label, value, options, onChange }: Props<T>) {
    return (
        <div
            role="radiogroup"
            aria-label={label}
            className="inline-flex flex-wrap gap-1 rounded-lg border bg-background p-1"
        >
            {options.map((option) => (
                <button
                    key={option.value}
                    type="button"
                    role="radio"
                    aria-checked={value === option.value}
                    onClick={() => onChange(option.value)}
                    className={cn(
                        'rounded-md px-3 py-1 font-mono text-xs font-medium text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50',
                        value === option.value && 'bg-brand-soft text-brand hover:text-brand',
                    )}
                >
                    {option.label}
                </button>
            ))}
        </div>
    );
}
