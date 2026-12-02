use laravel::config::Section;

/// The reverse proxies in front of the app whose `X-Forwarded-*` headers may be believed.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// Comma-separated addresses or networks, or `*` for any. Empty means the app is reached directly.
    #[env("TRUSTED_PROXIES", default = "")]
    pub trusted: String,
}

impl Proxies {
    pub fn list(&self) -> Vec<&str> {
        self.trusted
            .split(',')
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .collect()
    }
}
