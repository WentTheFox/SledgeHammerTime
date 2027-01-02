use laravel::config::Section;
use laravel::console::{Console, command};
use laravel::http::client::{self, Error};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::{DiscordBot, DiscordBotList, TopGg};
use crate::config::site::Site;
use crate::models::BotCommand;

/// Tell Top.gg how many servers the bot is in
#[command("botlists:update-top-gg-stats")]
async fn update_top_gg_stats(
    console: &mut Console,
    top_gg: Section<TopGg>,
    discord: Section<DiscordBot>,
    site: Section<Site>,
) -> laravel::Result<u8> {
    let (Some(token), Some(client_id)) = (&top_gg.token, &site.discord_client_id) else {
        console.warn("The Top.gg token and the Discord client ID are required to use this command.");
        return Ok(1);
    };

    let stats = json!({ "server_count": guild_count(&discord).await? });
    console.info(format!("Updating Top.gg bot stats…\n{stats}"));

    post_with_retries(&top_gg.base_url, &format!("/bots/{client_id}/stats"), token, &stats).await?;
    console.info("Bot stats on Top.gg updated successfully");

    Ok(0)
}

/// Tell DiscordBotList how many servers the bot is in
#[command("botlists:update-discord-bot-list-stats")]
async fn update_discord_bot_list_stats(
    console: &mut Console,
    list: Section<DiscordBotList>,
    discord: Section<DiscordBot>,
) -> laravel::Result<u8> {
    let (Some(token), Some(bot_id)) = (&list.token, &list.bot_id) else {
        console.warn("The DiscordBotList token and bot ID are required to use this command.");
        return Ok(1);
    };

    let stats = json!({ "guilds": guild_count(&discord).await? });
    console.info(format!("Updating DiscordBotList bot stats…\n{stats}"));

    post_with_retries(&list.base_url, &format!("/bots/{bot_id}/stats"), token, &stats).await?;
    console.info("Bot stats on DiscordBotList updated successfully");

    Ok(0)
}

/// List the bot's commands on DiscordBotList
#[command("botlists:update-discord-bot-list-commands")]
async fn update_discord_bot_list_commands(console: &mut Console, list: Section<DiscordBotList>) -> laravel::Result<u8> {
    let (Some(token), Some(bot_id)) = (&list.token, &list.bot_id) else {
        console.warn("The DiscordBotList token and bot ID are required to use this command.");
        return Ok(1);
    };

    let commands: Vec<Value> = BotCommand::query()
        .filter(BotCommand::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|command| json!({ "name": command.name, "description": command.description, "type": command.kind }))
        .collect();
    console.info(format!(
        "Updating DiscordBotList bot commands for {} commands…",
        commands.len()
    ));

    client::post(format!("{}/bots/{bot_id}/commands", list.base_url))
        .header("authorization", token.as_str())
        .json(commands)
        .ensure_successful()
        .await?;
    console.info("Bot commands on DiscordBotList updated successfully");

    Ok(0)
}

/// The server count Discord itself reports, which stays right however the bot is deployed
async fn guild_count(discord: &DiscordBot) -> laravel::Result<i64> {
    let application: Value = client::get(format!("{}/applications/@me", discord.base_url))
        .header(
            "authorization",
            format!("Bot {}", discord.token.as_deref().unwrap_or_default()),
        )
        .accept_json()
        .ensure_successful()
        .await?
        .json()?;

    Ok(application["approximate_guild_count"].as_i64().unwrap_or_default())
}

/// A failed request is retried when Discord's neighbours are rate limiting or struggling, and fails the command otherwise
async fn post_with_retries(base_url: &str, path: &str, token: &str, body: &Value) -> laravel::Result<()> {
    client::post(format!("{base_url}{path}"))
        .header("authorization", token)
        .json(body)
        .timeout(15.seconds())
        .retry(3, 2.seconds())
        .retry_when(|error, _attempt| match error {
            Error::Connection(_) => true,
            Error::Status(response) => response.status() == 429 || response.server_error(),
            _ => false,
        })
        .ensure_successful()
        .await?;

    Ok(())
}
