use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Site {
    #[env("DEVELOPER_URL", default = "https://went.tf")]
    pub developer_url: String,

    #[env(
        "DEVELOPER_AVATAR_URL",
        default = "https://gravatar.com/avatar/f341ebe7cfc73b35ff4ec66897b5c30d?size=64"
    )]
    pub developer_avatar_url: String,

    #[env("CROWDIN_PROJECT_IDENTIFIER", default = "sledgehammertime")]
    pub crowdin_project_identifier: String,

    #[env("DISCORD_INVITE_URL")]
    pub discord_invite_url: Option<String>,

    /// The application the add-bot links install, from the Discord developer portal
    #[env("DISCORD_CLIENT_ID")]
    pub discord_client_id: Option<String>,

    /// The commit the image was built from; the first seven characters are what the deploy checks compare
    #[env("GIT_COMMIT_HASH", default = "dev")]
    pub build: String,

    /// The cookie that keeps a visitor's picker settings, so the server can render their theme
    #[env("SETTINGS_COOKIE_NAME", default = "hammertime_settings")]
    pub settings_cookie_name: String,

    #[env("APP_STATUS_PAGE_URL")]
    pub status_page_url: Option<String>,

    /// The API server, whose OpenAPI document the API page shows
    #[env("PUBLIC_API_URL", default = "https://api.hammertime.cyou")]
    pub public_api_url: String,

    /// Shared with the API server, which is the only caller of the `/internal` endpoints
    #[env("INTERNAL_API_SECRET")]
    pub internal_api_secret: Option<String>,
}
