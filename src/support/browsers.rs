use std::sync::LazyLock;

use regex::Regex;

/// What of a request tells a person's browser from a program
#[derive(Debug, Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Client {
    pub user_agent: Option<String>,
    pub sec_fetch_mode: Option<String>,
    pub accept_language: Option<String>,
}

const RELEASE_CYCLE_DAYS: i64 = 28;
const MAX_RELEASES_BEHIND: i64 = 30;
/// A release of each browser and when it came out, which the current version is counted from
const CHROME_ANCHOR: (i64, i64) = (140, 1_756_771_200);
const FIREFOX_ANCHOR: (i64, i64) = (143, 1_757_980_800);

static CRAWLER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)bot\b|bot/|crawl|spider|slurp|scrape|scrapy|facebookexternalhit|embedly|preview|headless|lighthouse|pingdom|uptime|monitor|ia_archiver|archive\.org|wget|curl/|python-requests|python-urllib|aiohttp|httpx|go-http-client|java/|okhttp|libwww|apache-httpclient|node-fetch|axios|undici|semrush|ahrefs|mj12|dotbot|petalbot|bytespider|gptbot|claudebot|ccbot|bingpreview|discordbot|telegrambot|whatsapp|slackbot|twitterbot|linkedinbot|mediapartners",
    )
    .expect("the pattern is valid")
});
static CHROME_OR_FIREFOX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(Chrome|Firefox)/(\d+)\.").expect("the pattern is valid"));

impl Client {
    /// Whether this is a program: a crawler, a browser from years ago that nobody uses, or one that sends none of what a real
    /// browser sends
    pub fn is_crawler(&self, now: i64) -> bool {
        self.is_known_crawler() || self.is_outdated(now) || self.is_synthetic()
    }

    fn is_known_crawler(&self) -> bool {
        self.user_agent.as_deref().is_some_and(|agent| CRAWLER.is_match(agent))
    }

    fn is_outdated(&self, now: i64) -> bool {
        let Some(agent) = self.user_agent.as_deref() else {
            return false;
        };
        let Some(captures) = CHROME_OR_FIREFOX.captures(agent) else {
            return false;
        };
        let version: i64 = captures[2].parse().unwrap_or(i64::MAX);

        version < estimate_current_version(&captures[1], now) - MAX_RELEASES_BEHIND
    }

    /// A browser's own user agent without the headers a browser sends with a page visit
    fn is_synthetic(&self) -> bool {
        let claims_to_be_a_browser = self
            .user_agent
            .as_deref()
            .is_some_and(|agent| CHROME_OR_FIREFOX.is_match(agent));

        claims_to_be_a_browser
            && (self.sec_fetch_mode.as_deref().unwrap_or_default().is_empty()
                || self.accept_language.as_deref().unwrap_or_default().is_empty())
    }
}

/// The newest version of a browser at a time, from how often it is released
pub fn estimate_current_version(browser: &str, now: i64) -> i64 {
    let (version, released_at) = if browser == "Chrome" {
        CHROME_ANCHOR
    } else {
        FIREFOX_ANCHOR
    };
    let days_since = (now - released_at).div_euclid(86_400);

    version + days_since.max(0) / RELEASE_CYCLE_DAYS
}
