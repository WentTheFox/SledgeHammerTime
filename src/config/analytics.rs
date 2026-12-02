use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Analytics {
    /// Counts page views and shows the analytics page
    #[env("ANALYTICS_ENABLED", default = true)]
    pub enabled: bool,

    #[env("ANALYTICS_CACHE_ENABLED", default = true)]
    pub cache_enabled: bool,

    #[env("ANALYTICS_CACHE_TTL_MINUTES", default = 10)]
    pub cache_ttl_minutes: u64,

    /// How many days the analytics page looks back
    #[env("ANALYTICS_WINDOW_DAYS", default = 90)]
    pub window_days: i64,
}
