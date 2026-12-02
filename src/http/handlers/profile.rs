use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::models::{CrowdinUser, DiscordUser, User};
use crate::support::locales;

pub async fn edit(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(Redirect::to("/auth/discord/redirect").into_response());
    };

    let discord_users: Vec<_> = user
        .discord_users()
        .get()
        .await?
        .iter()
        .map(DiscordUser::for_display)
        .collect();
    let crowdin_users: Vec<_> = user
        .crowdin_users()
        .get()
        .await?
        .iter()
        .map(CrowdinUser::for_display)
        .collect();
    let locale = locales::for_request(&request);

    Ok(inertia::render(
        "Profile/IndexComponent",
        props! {
            translations => translator().namespaces(locale, &["global", "actions", "profile", "timestampPicker"]),
            discordUsers => discord_users,
            crowdinUsers => crowdin_users,
        },
    )
    .into_response())
}

/// The timestamp formats a person may hide from the picker
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
pub enum HideableFormat {
    #[serde(rename = "d")]
    ShortDate,
    #[serde(rename = "f")]
    ShortFull,
    #[serde(rename = "t")]
    ShortTime,
    #[serde(rename = "D")]
    LongDate,
    #[serde(rename = "F")]
    LongFull,
    #[serde(rename = "s")]
    ShortCompact,
    #[serde(rename = "S")]
    LongCompact,
    #[serde(rename = "R")]
    Relative,
    #[serde(rename = "T")]
    LongTime,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileInformation {
    #[validate(required, max_length(50))]
    pub name: String,
    pub hidden_formats: Option<Vec<HideableFormat>>,
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<ProfileInformation>) -> laravel::Result<Redirect> {
    let Some(mut user) = auth.user().await? else {
        laravel::abort!(401);
    };

    let hidden_formats = form.hidden_formats.map(|formats| json!(formats));
    let name = form.name;
    update!(user { name, hidden_formats }).await?;

    Ok(Redirect::to("/profile"))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    // The Discord accounts keep their bot settings, so they stay without an owner instead of going with the account
    for mut discord_user in user.discord_users().get().await? {
        update!(discord_user { user_id: None::<i64> }).await?;
    }

    auth.logout().await?;
    user.delete().await?;

    Ok(Redirect::to("/"))
}
