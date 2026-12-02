mod analytics;
mod bot_lists;
mod bot_token;
mod credits;
mod crowdin;
mod inspire;
mod page_cache;
mod read_only;
mod telemetry;
mod user_info;
mod webhook_deliveries;

use laravel::config::Section;
use laravel::schedule::{self, Schedule};

use crate::config::services::{DiscordBotList, TopGg};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("crowdin:fetch-translators").hourly();
    schedule.command("telemetry:calculate-usage").hourly();
    schedule.command("analytics:compress-page-views").daily();
    schedule.command("webhooks:compress-deliveries").daily();
    // The bot lists only get reports where their tokens are configured, which leaves beta out
    schedule
        .command("botlists:update-top-gg-stats")
        .hourly()
        .when(async |top_gg: Section<TopGg>| top_gg.token.is_some());
    schedule
        .command("botlists:update-discord-bot-list-stats")
        .hourly()
        .when(async |list: Section<DiscordBotList>| list.token.is_some() && list.bot_id.is_some());
    schedule
        .command("botlists:update-discord-bot-list-commands")
        .daily()
        .when(async |list: Section<DiscordBotList>| list.token.is_some() && list.bot_id.is_some());
}
