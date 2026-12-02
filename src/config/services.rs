use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Crowdin {
    #[env("CROWDIN_API_KEY")]
    pub api_key: Option<String>,
    #[env("CROWDIN_BASE_URL", default = "https://api.crowdin.com/api/v2")]
    pub base_url: String,
    #[env("CROWDIN_PROJECT_ID")]
    pub project_id: Option<i64>,
    /// A translator who is also the developer, who the credits leave out
    #[env("CROWDIN_DEVELOPER_ID")]
    pub developer_id: Option<i64>,
}
