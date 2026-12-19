use laravel::prelude::*;

use crate::http::handlers::{
    account_links, add_bot, analytics, api, api_info, api_keys, auth, bot_info, bot_info_usage, bot_logins,
    contributor_credits, credit_overrides, discord, frontend, local_settings, local_user_infos, localization,
    not_found, picker, profile, profile_crowdin_users, profile_discord_users, profile_github_users, public_files,
    settings, sitemap, static_pages, status, translation_progress, webhook_delivery_stats, welcome,
};
use crate::http::middleware::{redirect_to_detected_language, require_language_in_url};

pub fn routes(route: &mut Router, login_enabled: bool) {
    route.middleware(redirect_to_detected_language).group(|route| {
        route.get("/", picker::show);
    });

    route.get("/robots.txt", public_files::robots);
    route.get("/favicon.ico", public_files::favicon);
    route.get("/sitemap.xml", sitemap::show);
    route.get("/status", status::show);
    route.get("/discord", discord::show);
    route.get("/legal", static_pages::legal);
    route.get("/design", static_pages::design);
    route.get("/app", bot_info::show);
    route.get("/api", api_info::show);
    route.get("/analytics", analytics::show);
    route.get("/add-bot", static_pages::add_bot);
    route.get("/add-bot/{install_type}", add_bot::show);
    route.get("/frontend/user-info", frontend::user_info);
    route.get("/frontend/translation-progress/{language}", translation_progress::show);
    route.get("/frontend/local-user-info/{provider}/{id}", local_user_infos::show);
    route.get("/frontend/analytics", analytics::data);
    route.get("/frontend/app-usage", bot_info_usage::show);
    route.get("/frontend/webhook-delivery-stats", webhook_delivery_stats::show);
    route.get("/frontend/ntp", api::ntp);
    route.get("/frontend/local-settings", local_settings::show);
    route.post("/frontend/local-settings", local_settings::store);
    if login_enabled {
        route.get("/login", auth::login);
        // The framework sends the provider back to /auth/{provider}/callback unless DISCORD_REDIRECT_URI says otherwise, and
        // the PHP app registered /oauth/callback/{provider} with Discord, so both work
        route.get("/auth/{provider}/redirect", auth::redirect);
        route.get("/auth/{provider}/callback", auth::callback);
        route.get("/oauth/redirect/{provider}", auth::redirect);
        route.get("/oauth/callback/{provider}", auth::callback);
        // Where Discord sends someone who is logged in and adds another account (DISCORD_AUTH_REDIRECT_URI)
        route.get("/oauth/callback-auth/{provider}", auth::callback_authenticated);
        route.post("/profile/account-links/{provider}", account_links::store);
        route.get("/bot-login/{discord_user_id}/{locale}", bot_logins::show);
        route.post("/bot-login/{discord_user_id}/{locale}", bot_logins::store);
    }
    route.put("/contributor-credits/{github_id}", contributor_credits::upsert);
    route.delete("/contributor-credits/{github_id}", contributor_credits::destroy);
    route.delete(
        "/contributor-credits/{github_id}/proposal",
        contributor_credits::cancel_proposal,
    );
    route.post("/logout", auth::logout);
    route.get("/settings", settings::edit);
    route.put("/settings/{discord_user_id}", settings::update);
    route.get("/profile", profile::edit);
    route.patch("/profile", profile::update);
    route.delete("/profile", profile::destroy);
    route.delete(
        "/profile/discord-users/{discord_user_id}",
        profile_discord_users::destroy,
    );
    route.delete(
        "/profile/crowdin-users/{crowdin_user_id}",
        profile_crowdin_users::destroy,
    );
    route.delete("/profile/github-users/{github_user_id}", profile_github_users::destroy);
    route.put(
        "/credit-overrides/{crowdin_user}/{language_code}",
        credit_overrides::upsert,
    );
    route.put(
        "/credit-overrides/{crowdin_user}/{language_code}/copy",
        credit_overrides::copy,
    );
    route.delete(
        "/credit-overrides/{crowdin_user}/{language_code}",
        credit_overrides::destroy,
    );
    route.delete(
        "/credit-overrides/{crowdin_user}/{language_code}/proposal",
        credit_overrides::cancel_proposal,
    );
    route.post("/api-keys", api_keys::store);
    route.post("/api-keys/{token_id}/rotate", api_keys::rotate);
    route.delete("/api-keys/{token_id}", api_keys::destroy);
    route.get("/welcome", welcome::show);
    route.get("/localization", localization::show);

    // A fixed path such as /status wins over the {language} placeholder, and the middleware answers 404 for anything that
    // is not a language
    route.middleware(require_language_in_url).group(|route| {
        route.get("/{language}", picker::show);
        route.get("/{language}/discord", discord::show);
        if login_enabled {
            route.get("/{language}/login", auth::login);
        }
        route.get("/{language}/legal", static_pages::legal);
        route.get("/{language}/design", static_pages::design);
        route.get("/{language}/app", bot_info::show);
        route.get("/{language}/api", api_info::show);
        route.get("/{language}/analytics", analytics::show);
        route.get("/{language}/add-bot", static_pages::add_bot);
        route.get("/{language}/add-bot/{install_type}", add_bot::show);
        route.get("/{language}/settings", settings::edit);
        route.get("/{language}/profile", profile::edit);
        if login_enabled {
            route.get("/{language}/oauth/redirect/{provider}", auth::redirect);
            route.get("/{language}/oauth/callback/{provider}", auth::callback);
            route.get(
                "/{language}/oauth/callback-auth/{provider}",
                auth::callback_authenticated,
            );
        }
    });

    route.fallback(not_found::show);
}
