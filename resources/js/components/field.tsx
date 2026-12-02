import type { ComponentProps } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';

interface Props extends ComponentProps<typeof Input> {
    name: string;
    label: string;
    hint?: string;
    error?: string;
}

export function Field({ name, label, hint, error, ...input }: Props) {
    const describedBy = error ? `${name}-error` : hint ? `${name}-hint` : undefined;

    return (
        <div className="grid content-start gap-2">
            <Label htmlFor={name}>{label}</Label>
            <Input id={name} name={name} aria-invalid={Boolean(error)} aria-describedby={describedBy} {...input} />
            {error ? (
                <p id={`${name}-error`} className="text-sm text-destructive">
                    {error}
                </p>
            ) : (
                hint && (
                    <p id={`${name}-hint`} className="text-sm text-muted-foreground">
                        {hint}
                    </p>
                )
            )}
        </div>
    );
}
