export interface TwoFactorStatus {
    enabled: boolean;
    recovery_codes_left: number;
}

/** Flashed once, when someone starts turning two-factor authentication on. */
export interface TwoFactorSetup {
    secret: string;
    /** An SVG data URL drawn by the server. */
    qr_code: string;
}
