use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::{ApiTokens, BotTokens};
use crate::http::handlers::{
    api, bot_commands, bot_login_links, bot_timezones, command_telemetry, credit_override_reviews,
    discord_user_settings, faq_entries, webhook_deliveries,
};

pub fn routes(route: &mut Router) {
    route.middleware(Throttle::per_minute(60)).group(|route| {
        route.get("/version", api::version);
        route.get("/ntp", api::ntp);

        route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
            route.get("/user", api::user);
            route.get("/crowdin-translator-credits", api::crowdin_translator_credits);
        });

        route.middleware(Authenticate::via::<BotTokens>()).group(|route| {
            route.put("/bot-commands", bot_commands::update);
            route.put("/bot-timezones", bot_timezones::update);
            route.post("/import-crowdin-translators", api::import_crowdin_translators);
            route.put("/faq-entries", faq_entries::update);
            route.post("/command-telemetry", command_telemetry::store);
            route.post("/webhook-deliveries", webhook_deliveries::store);
            route.post("/login-link/{discord_user_id}/{locale}", bot_login_links::store);
            route.get("/settings/{discord_user_id}", discord_user_settings::show);
            route.post("/credit-overrides/{proposal}/review", credit_override_reviews::store);
        });
    });
}
