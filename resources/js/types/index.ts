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
    min_response_ms: number | null;
    max_response_ms: number | null;
}

export interface MonitorSummary {
    id: number;
    name: string;
    kind: MonitorKind;
    target: string | null;
    status: MonitorStatus;
    paused: boolean;
    last_checked_at: string | null;
    status_changed_at: string | null;
    interval_seconds: number;
    checks: number;
    failures: number;
    uptime: number | null;
    avg_response_ms: number | null;
    buckets: Bucket[];
}

export type DnsRecordType = 'A' | 'AAAA' | 'CNAME' | 'MX' | 'NS' | 'TXT';

/** The flat shape the monitor form sends; fields that don't apply to the chosen kind stay empty. */
export interface MonitorFormData {
    id?: number;
    name: string;
    kind: MonitorKind;
    interval_seconds: number | '';
    timeout_seconds: number | '';
    retries: number | '';
    url?: string | null;
    expected_status?: number | '' | null;
    keyword?: string | null;
    json_path?: string | null;
    json_equals?: string | null;
    host?: string | null;
    port?: number | '' | null;
    record_type?: DnsRecordType | null;
    expected?: string | null;
    min_days_remaining?: number | '' | null;
}

export type Range = '24h' | '7d' | '30d';

export interface CheckResult {
    id: number;
    up: boolean;
    response_time_ms: number | null;
    message: string | null;
    checked_at: string;
}
