use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::BotTokens;
use crate::http::handlers::{
    api, bot_commands, bot_login_links, credit_override_reviews, discord_user_settings, webhook_deliveries,
};

pub fn routes(route: &mut Router) {
    route.get("/version", api::version);
    route.get("/ntp", api::ntp);

    route.middleware(Authenticate::via::<BotTokens>()).group(|route| {
        route.put("/bot-commands", bot_commands::update);
        route.post("/webhook-deliveries", webhook_deliveries::store);
        route.post("/login-link/{discord_user_id}/{locale}", bot_login_links::store);
        route.get("/settings/{discord_user_id}", discord_user_settings::show);
        route.post("/credit-overrides/{proposal}/review", credit_override_reviews::store);
    });
}
