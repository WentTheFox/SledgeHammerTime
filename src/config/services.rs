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

/// The OAuth App for linking GitHub accounts. The social driver reads the same variables, this is for knowing whether to offer it.
#[derive(Debug, Clone, Section)]
pub struct Github {
    #[env("GITHUB_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GITHUB_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    /// The main developer's GitHub user ID: the person behind the "Developed by" credit
    #[env("GITHUB_DEVELOPER_ID", default = "81610442")]
    pub developer_id: String,
    /// The main developer's GitHub login, for linking to their profile until they link the account themselves
    #[env("GITHUB_DEVELOPER_LOGIN", default = "WentTheFox")]
    pub developer_login: String,
    /// People who asked not to be in the contributor credits: GitHub logins or user IDs, separated by spaces or commas
    #[env("GITHUB_CONTRIBUTORS_EXCLUDE", default = "")]
    pub contributors_exclude: String,
}

impl Github {
    pub fn configured(&self) -> bool {
        [&self.client_id, &self.client_secret]
            .iter()
            .all(|value| value.as_deref().is_some_and(|value| !value.is_empty()))
    }
}

#[derive(Debug, Clone, Section)]
pub struct CreditsReview {
    /// Where a proposed change to the credits is posted for the reviewers
    #[env("DISCORD_CREDITS_WEBHOOK_URL")]
    pub webhook_url: Option<String>,
    #[env("DISCORD_CREDITS_REVIEWER_ROLE_ID")]
    pub reviewer_role_id: Option<String>,
}

/// What the bot-list reports need to ask Discord for the server count
#[derive(Debug, Clone, Section)]
pub struct DiscordBot {
    #[env("DISCORD_BOT_TOKEN")]
    pub token: Option<String>,
    #[env("DISCORD_API_BASE_URL", default = "https://discord.com/api/v10")]
    pub base_url: String,
}

#[derive(Debug, Clone, Section)]
pub struct TopGg {
    #[env("TOP_GG_TOKEN")]
    pub token: Option<String>,
    #[env("TOP_GG_BASE_URL", default = "https://top.gg/api")]
    pub base_url: String,
}

#[derive(Debug, Clone, Section)]
pub struct DiscordBotList {
    #[env("DISCORD_BOT_LIST_TOKEN")]
    pub token: Option<String>,
    #[env("DISCORD_BOT_LIST_BOT_ID")]
    pub bot_id: Option<String>,
    #[env("DISCORD_BOT_LIST_BASE_URL", default = "https://discordbotlist.com/api/v1")]
    pub base_url: String,
}
