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

    /// Needed to revoke the tokens of Discord accounts that are unlinked
    #[env("DISCORD_CLIENT_SECRET")]
    pub discord_client_secret: Option<String>,

    /// The commit the image was built from; the first seven characters are what the deploy checks compare
    #[env("GIT_COMMIT_HASH", default = "dev")]
    pub build: String,

    /// The cookie that keeps a visitor's picker settings, so the server can render their theme
    #[env("SETTINGS_COOKIE_NAME", default = "hammertime_settings")]
    pub settings_cookie_name: String,

    /// The public status page the sidebar links to; set it to an empty value to hide the link
    #[env("APP_STATUS_PAGE_URL", default = "https://status.hammertime.cyou")]
    pub status_page_url: String,

    #[env("DEVELOPER_CONTACT_URL", default = "https://went.tf/#contact")]
    pub developer_contact_url: String,

    /// The reverse proxies whose X-Forwarded-* headers are believed: comma-separated IPs or CIDRs, or `*`. None by default.
    #[env("TRUSTED_PROXIES", default = "")]
    pub trusted_proxies: String,

    /// Hostnames the app answers to besides the one in APP_URL and its subdomains, comma-separated: the service names the bot
    /// reaches it by inside the cluster
    #[env("TRUSTED_HOSTS", default = "")]
    pub trusted_hosts: String,

    /// Reads are served and writes get a 503 for as long as it is set, e.g. while cutting over to a new server
    #[env("APP_READ_ONLY", default = false)]
    pub read_only: bool,

    /// Where browsers report what the content security policy would have blocked; no policy is sent when it is empty
    #[env("CSP_REPORT_URI", default = "")]
    pub csp_report_uri: String,

    /// Enforce the policy instead of only reporting
    #[env("CSP_ENFORCE", default = false)]
    pub csp_enforce: bool,

    /// Image hosts the policy allows on top of the built-in ones, separated by spaces
    #[env("CSP_IMG_SRC_EXTRA", default = "")]
    pub csp_img_src_extra: String,

    /// When off, every route that starts or completes a login is left out, so it is a 404 and the links to it disappear
    #[env("AUTH_LOGIN_ENABLED", default = true)]
    pub login_enabled: bool,

    /// The cookie visitors set on the privacy page to opt out of performance monitoring
    #[env("TRACE_OPT_OUT_COOKIE", default = "ht_trace_optout")]
    pub trace_opt_out_cookie: String,

    /// Where the deploy-window flag lives, which the `readonly` command writes; storage/framework/readonly by default
    #[env("APP_READ_ONLY_FLAG")]
    pub read_only_flag: Option<String>,

    /// The API server, whose OpenAPI document the API page shows
    #[env("PUBLIC_API_URL", default = "https://api.hammertime.cyou")]
    pub public_api_url: String,

    /// The user the Discord bot's tokens belong to, the same one the PHP app uses. Nothing is a bot token while it is not set.
    #[env("APP_CONSOLE_USER_UUID")]
    pub console_user_uuid: Option<String>,

    /// The PHP site this app replaced, which the sidebar offers to switch to
    #[env("SITE_SWITCH_URL", default = "https://beta.hammertime.cyou")]
    pub site_switch_url: String,

    /// Shared with that site alone, so it can be told who is switching over; nobody stays signed in across while it is unset
    #[env("SITE_SWITCH_SECRET")]
    pub site_switch_secret: Option<String>,

    /// Shared with the API server, which is the only caller of the `/internal` endpoints
    #[env("INTERNAL_API_SECRET")]
    pub internal_api_secret: Option<String>,
}
