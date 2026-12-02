use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct PageCache {
    #[env("APP_PAGE_CACHE_ENABLED", default = false)]
    pub enabled: bool,

    /// Raise it to drop every cached page by hand
    #[env("APP_PAGE_CACHE_VERSION", default = 0)]
    pub version: u32,

    /// Cached HTML names the hashed assets of the build that rendered it, so every build keeps its own pages
    #[env("GIT_COMMIT_HASH", default = "dev")]
    pub build: String,
}
