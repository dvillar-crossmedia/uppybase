const locale = () => (typeof document === 'undefined' ? 'en' : document.documentElement.lang || 'en');

export function formatUptime(uptime: number | null): string {
    if (uptime === null) {
        return '–';
    }

    return new Intl.NumberFormat(locale(), {
        style: 'percent',
        maximumFractionDigits: 2,
        // Rounding 99.996% up to 100% would hide a failure.
        roundingMode: 'floor',
    }).format(uptime);
}

export function formatDuration(milliseconds: number | null): string {
    if (milliseconds === null) {
        return '–';
    }

    return milliseconds < 1000
        ? `${milliseconds} ms`
        : `${new Intl.NumberFormat(locale(), { maximumFractionDigits: 2 }).format(milliseconds / 1000)} s`;
}

export function formatRelative(timestamp: string, now = Date.now()): string {
    const seconds = Math.round((new Date(timestamp).getTime() - now) / 1000);
    const format = new Intl.RelativeTimeFormat(locale(), { numeric: 'auto', style: 'narrow' });

    if (Math.abs(seconds) < 60) {
        return format.format(seconds, 'second');
    }

    if (Math.abs(seconds) < 3600) {
        return format.format(Math.round(seconds / 60), 'minute');
    }

    if (Math.abs(seconds) < 86400) {
        return format.format(Math.round(seconds / 3600), 'hour');
    }

    return format.format(Math.round(seconds / 86400), 'day');
}

export function formatTimeRange(startSeconds: number, lengthSeconds: number): string {
    const time = new Intl.DateTimeFormat(locale(), { hour: '2-digit', minute: '2-digit' });

    return time.formatRange(new Date(startSeconds * 1000), new Date((startSeconds + lengthSeconds) * 1000));
}
