use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Monitoring {
    /// Whether saving a monitor in the dashboard looks its host up, to catch a mistyped address.
    #[env("VERIFY_MONITOR_HOSTS", default = true)]
    pub verify_hosts: bool,
}
