export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

export interface SharedProps {
    name: string;
    auth: { user: AuthUser | null };
    status: string | null;
    [key: string]: unknown;
}

export type MonitorStatus = 'pending' | 'up' | 'down';

export type MonitorKind = 'http' | 'tcp' | 'ping' | 'dns' | 'certificate' | 'push';

export interface Bucket {
    /** Unix seconds at which the bucket starts. */
    starts_at: number;
    checks: number;
    failures: number;
    avg_response_ms: number | null;
}

export interface MonitorSummary {
    id: number;
    name: string;
    kind: MonitorKind;
    target: string | null;
    status: MonitorStatus;
    paused: boolean;
    last_checked_at: string | null;
    uptime: number | null;
    avg_response_ms: number | null;
    buckets: Bucket[];
}
