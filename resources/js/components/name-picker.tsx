import { Check, Plus, X } from 'lucide-react';
import { useId, useState, type KeyboardEvent } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';

interface Props {
    id: string;
    label: string;
    hint: string;
    placeholder: string;
    /** The chosen name; `null` for none. */
    value: string | null;
    /** Names to suggest, already in the order to show them. */
    options: string[];
    maxLength: number;
    error?: string;
    onChange: (value: string | null) => void;
}

type Item = { name: string; isNew: boolean };

/**
 * One name, picked from suggestions or typed. A typed name nobody used before is created on save,
 * and a typed name that matches a suggestion in another case takes the suggestion's spelling.
 */
export function NamePicker({ id, label, hint, placeholder, value, options, maxLength, error, onChange }: Props) {
    const listId = useId();
    const [open, setOpen] = useState(false);
    const [active, setActive] = useState(-1);
    // Until the person types, every suggestion shows, so a chosen name doesn't hide the others...
    const [isFiltering, setFiltering] = useState(false);
    const text = value ?? '';
    const query = isFiltering ? text.trim().toLowerCase() : '';
    const exact = options.find((option) => option.toLowerCase() === text.trim().toLowerCase());
    const items: Item[] = [
        ...(query !== '' && !exact ? [{ name: text.trim(), isNew: true }] : []),
        ...options.filter((option) => option.toLowerCase().includes(query)).map((name) => ({ name, isNew: false })),
    ];
    const isOpen = open && items.length > 0;

    function type(next: string) {
        onChange(next === '' ? null : next);
        setOpen(true);
        setFiltering(true);
        setActive(-1);
    }

    function reveal() {
        setOpen(true);
        setFiltering(false);
    }

    function choose(item: Item) {
        onChange(item.name);
        setOpen(false);
        setActive(-1);
    }

    function settle() {
        setOpen(false);
        setActive(-1);

        if (exact && exact !== text) {
            onChange(exact);
        } else if (text !== text.trim()) {
            onChange(text.trim() === '' ? null : text.trim());
        }
    }

    function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            setOpen(true);

            if (items.length > 0) {
                const step = event.key === 'ArrowDown' ? 1 : -1;
                setActive((current) => (current + step + items.length) % items.length);
            }
        } else if (event.key === 'Enter' && isOpen && active >= 0) {
            event.preventDefault();
            choose(items[active]);
        } else if (event.key === 'Escape' && isOpen) {
            event.preventDefault();
            setOpen(false);
            setActive(-1);
        }
    }

    const optionId = (index: number) => `${listId}-${index}`;

    return (
        <div className="grid content-start gap-2">
            <Label htmlFor={id}>{label}</Label>
            <div className="relative">
                <Input
                    id={id}
                    name={id}
                    role="combobox"
                    autoComplete="off"
                    spellCheck={false}
                    value={text}
                    maxLength={maxLength}
                    placeholder={placeholder}
                    aria-expanded={isOpen}
                    aria-controls={listId}
                    aria-autocomplete="list"
                    aria-activedescendant={isOpen && active >= 0 ? optionId(active) : undefined}
                    aria-invalid={Boolean(error)}
                    aria-describedby={error ? `${id}-error` : `${id}-hint`}
                    onChange={(event) => type(event.target.value)}
                    onFocus={reveal}
                    onClick={reveal}
                    onBlur={settle}
                    onKeyDown={onKeyDown}
                    className={cn(text !== '' && 'pr-9')}
                />
                {text !== '' && (
                    <button
                        type="button"
                        onClick={() => onChange(null)}
                        aria-label={t('monitors.picker.clear', { label })}
                        className="absolute top-1/2 right-2 flex size-6 -translate-y-1/2 items-center justify-center rounded-sm text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
                    >
                        <X className="size-4" />
                    </button>
                )}
                <ul
                    id={listId}
                    role="listbox"
                    aria-label={t('monitors.picker.suggestions')}
                    hidden={!isOpen}
                    className="absolute inset-x-0 top-full z-50 mt-1 max-h-60 overflow-y-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md"
                >
                    {items.map((item, index) => (
                        <li
                            key={item.isNew ? '\u0000new' : item.name}
                            id={optionId(index)}
                            role="option"
                            aria-selected={index === active}
                            // Keeps focus in the input, so choosing doesn't first blur and close the list...
                            onMouseDown={(event) => event.preventDefault()}
                            onClick={() => choose(item)}
                            onMouseMove={() => setActive(index)}
                            className={cn(
                                'flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm select-none',
                                index === active && 'bg-brand-soft',
                            )}
                        >
                            {item.isNew ? (
                                <Plus className="size-4 shrink-0 text-muted-foreground" />
                            ) : (
                                <Check
                                    className={cn(
                                        'size-4 shrink-0 text-muted-foreground',
                                        item.name !== exact && 'invisible',
                                    )}
                                />
                            )}
                            <span className="truncate">
                                {item.isNew ? t('monitors.picker.create', { name: item.name }) : item.name}
                            </span>
                        </li>
                    ))}
                </ul>
            </div>
            {error ? (
                <p id={`${id}-error`} className="text-sm text-destructive">
                    {error}
                </p>
            ) : (
                <p id={`${id}-hint`} className="text-sm text-muted-foreground">
                    {hint}
                </p>
            )}
        </div>
    );
}
