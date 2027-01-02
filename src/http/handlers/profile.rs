use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use laravel_rust_i18n::laravel::translations;
use serde::{Deserialize, Serialize};
use serde_json::json;

use laravel::time::Timestamp;

use crate::config::services::Github;
use crate::jobs::refresh_user_info::RefreshDiscordUserInfo;
use crate::models::{
    ApiToken, ContributorCreditOverride, DiscordUser, GithubUser, Setting, Translator, USER_TYPE, User,
};
use crate::support::{crowdin, discord, github, locales};

/// Accounts are checked again when the profile is opened an hour after the last time
fn stale(updated_at: &Timestamp) -> bool {
    laravel::now().timestamp().as_second() - updated_at.as_second() > 3600
}

pub async fn edit(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(super::auth::guest_redirect(&request).into_response());
    };

    let mut discord_users = Vec::new();
    for account in user
        .discord_users()
        .order_by(DiscordUser::name.asc())
        .order_by(DiscordUser::id.asc())
        .get()
        .await?
    {
        let mut info = account.for_display();
        if stale(&account.updated_at) {
            info["staleAt"] = json!(laravel::now().timestamp().to_string());
            RefreshDiscordUserInfo {
                discord_user_id: account.id,
            }
            .dispatch()
            .await?;
        }
        discord_users.push(info);
    }
    let crowdin_users = crowdin::profile_accounts(&user).await?;
    let github_users: Vec<_> = user
        .github_users()
        .order_by(GithubUser::login.asc())
        .get()
        .await?
        .iter()
        .map(GithubUser::for_display)
        .collect();
    Ok(inertia::render(
        "Profile/IndexComponent",
        props! {
            translations => translations(&["global", "actions", "botInfo", "profile", "timestampPicker"]),
            discordUsers => discord_users,
            crowdinUsers => crowdin_users,
            githubUsers => github_users,
            contributorCredits => github::credits_of(&user).await?,
            githubLinkingEnabled => laravel::config().section::<Github>().configured(),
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

pub async fn update(auth: Auth<User>, input: ValidRequest<ProfileInformation>) -> laravel::Result<Redirect> {
    let Some(mut user) = auth.user().await? else {
        laravel::abort!(401);
    };

    let (form, request) = input.into_parts();
    let hidden_formats = form.hidden_formats.map(|formats| json!(formats));
    let name = form.name;
    update!(user { name, hidden_formats }).await?;

    let route = locales::url_segment_for_request(&request);
    Ok(Redirect::to(format!("/{route}/profile")))
}

pub async fn destroy(auth: Auth<User>) -> laravel::Result<Redirect> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };

    let discord_users = user.discord_users().get().await?;
    for discord_user in &discord_users {
        discord::revoke_stored_tokens(discord_user.id).await;
    }

    // Translation credits are public and not tied to the website account, so a Crowdin account that has any is only unlinked
    let mut credited = Vec::new();
    for account in user.crowdin_users().get().await? {
        if Translator::first_where(Translator::crowdin_user_id.eq(account.id))
            .await?
            .is_some()
        {
            crowdin::clear_stored_tokens(account.id).await;
            credited.push(account);
        }
    }

    auth.logout().await?;

    db::transaction(async |_| {
        for mut account in credited {
            update!(account {
                user_id: None::<laravel::str::Uuid>
            })
            .await?;
        }

        // Someone who hid their code credit stays hidden, what they chose to be shown as goes with the account
        for mut credit in ContributorCreditOverride::query()
            .filter(ContributorCreditOverride::created_by.eq(user.id))
            .get()
            .await?
        {
            if credit.hide {
                update!(credit {
                    display_name: None::<String>,
                    avatar_url: None::<String>,
                    url: None::<String>
                })
                .await?;
            } else {
                credit.delete().await?;
            }
        }

        // Api keys belong to the account polymorphically, so no foreign key removes them
        ApiToken::query()
            .filter(ApiToken::tokenable_type.eq(USER_TYPE) & ApiToken::tokenable_id.eq(user.id))
            .delete()
            .await?;

        // The Discord accounts stay without an owner, the bot keeps using
        // them, but their settings and tokens do not outlive the account they were made for.
        for mut discord_user in discord_users {
            Setting::query()
                .filter(Setting::discord_user_id.eq(discord_user.id))
                .delete()
                .await?;
            update!(discord_user {
                user_id: None::<laravel::str::Uuid>
            })
            .await?;
        }

        user.delete().await
    })
    .await?;

    Ok(Redirect::to("/"))
}
