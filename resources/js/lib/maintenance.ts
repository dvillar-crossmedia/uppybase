const locale = () => (typeof document === 'undefined' ? 'en' : document.documentElement.lang || 'en');

/** A UTC instant as the value of a `datetime-local` input, in the viewer's time zone. */
export function toLocalInput(timestamp: string | null): string {
    if (!timestamp) {
        return '';
    }

    const date = new Date(timestamp);
    const pad = (value: number) => String(value).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

/** A `datetime-local` value, read in the viewer's time zone, as the RFC 3339 UTC instant the server expects. */
export function fromLocalInput(value: string | null): string | null {
    if (!value) {
        return null;
    }

    const date = new Date(value);

    return Number.isNaN(date.getTime()) ? value : date.toISOString().replace(/\.\d{3}Z$/, 'Z');
}

export function timeZoneName(): string {
    return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

export function formatWindow(startsAt: string, endsAt: string): string {
    return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' }).formatRange(
        new Date(startsAt),
        new Date(endsAt),
    );
}

export function formatMoment(timestamp: string): string {
    return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(timestamp));
}
