export type MaintenanceState = 'active' | 'upcoming' | 'past';

export interface MaintenanceWindowSummary {
    id: string;
    title: string;
    description: string | null;
    starts_at: string;
    ends_at: string;
    all_monitors: boolean;
    /** Names of the chosen monitors; empty when the window covers all of them. */
    monitors: string[];
    state: MaintenanceState;
}

/** Times are UTC instants from the server and local `datetime-local` values while the form is being edited. */
export interface MaintenanceWindowFormData {
    id?: string;
    title: string;
    description: string | null;
    starts_at: string | null;
    ends_at: string | null;
    all_monitors: boolean;
    monitor_ids: string[];
}

/** An active or upcoming window that covers the monitor being viewed. */
export interface MonitorMaintenance {
    id: string;
    title: string;
    starts_at: string;
    ends_at: string;
    active: boolean;
}

/** What visitors of a status page learn about planned work: no ids, and only the page's own monitors. */
export interface PublicMaintenance {
    title: string;
    description: string | null;
    starts_at: string;
    ends_at: string;
    active: boolean;
    monitors: string[];
}
