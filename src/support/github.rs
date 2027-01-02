use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::db;
use laravel::http::client;
use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::config::services;
use crate::config::site::Site;
use crate::models::{
    ContributorCreditOverride, ContributorCreditOverrideProposal, GithubContributor, GithubUser, User,
};
use crate::support::avatars;

const CONTRIBUTORS_URL: &str = "https://api.github.com/repos/WentTheFox/SledgeHammerTime/contributors";

/// Shown until the first sync with GitHub has run
const INITIAL_CONTRIBUTORS: [(i64, &str); 2] = [(210107275, "Jackappleteam"), (65928584, "thatkev")];

/// crowdin-bot and claude, which GitHub reports as ordinary users
const NEVER_CREDITED: [i64; 2] = [58_779_643, 81_847];

pub fn is_developer(id: i64) -> bool {
    laravel::config().section::<services::Github>().developer_id.parse() == Ok(id)
}

fn is_credited(id: i64, login: &str) -> bool {
    let excluded = laravel::config()
        .section::<services::Github>()
        .contributors_exclude
        .clone();

    !NEVER_CREDITED.contains(&id)
        && !excluded
            .split([' ', ','])
            .any(|entry| entry.eq_ignore_ascii_case(login) || entry.parse() == Ok(id))
}

/// Links a GitHub account to the person who is logged in. Replaces the framework's own driver, which asks for email addresses.
pub struct Github;

impl Driver for Github {
    fn authorize_url(&self) -> String {
        "https://github.com/login/oauth/authorize".to_owned()
    }

    fn token_url(&self) -> String {
        "https://github.com/login/oauth/access_token".to_owned()
    }

    // No scopes: a token without any can read the public profile, which is all that is shown
    fn scopes(&self) -> &[&str] {
        &[]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        let user: Value = client::get("https://api.github.com/user")
            .token(tokens.access_token())
            .accept("application/vnd.github+json")
            .user_agent("HammerTime")
            .ensure_successful()
            .await
            .and_then(|response| response.json())
            .map_err(|error| social::Error::Provider(error.to_string()))?;

        Ok(Profile {
            id: user["id"].as_i64().map(|id| id.to_string()).unwrap_or_default(),
            name: user["name"].as_str().map(str::to_owned),
            nickname: user["login"].as_str().map(str::to_owned),
            email: None,
            avatar: user["avatar_url"].as_str().map(str::to_owned),
            raw: user,
        })
    }
}

pub fn display(id: i64, login: &str, name: Option<&str>) -> Value {
    json!({
        "id": id,
        "login": login,
        "name": name.filter(|name| !name.trim().is_empty()),
        "url": format!("https://github.com/{login}"),
        // Addressed by ID, so it follows both a new picture and a new login
        "avatarUrl": format!("https://avatars.githubusercontent.com/u/{id}?s=64"),
    })
}

/// Everyone who is credited for code besides the main developer, including people who hid themselves
async fn people() -> Vec<(i64, String)> {
    let synced = GithubContributor::query()
        .order_by(GithubContributor::contributions.desc())
        .order_by(GithubContributor::id.asc())
        .get()
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the GitHub contributors"))
        .unwrap_or_default();
    let mut people: Vec<(i64, String)> = if synced.is_empty() {
        INITIAL_CONTRIBUTORS.map(|(id, login)| (id, login.to_owned())).to_vec()
    } else {
        synced.into_iter().map(|person| (person.id, person.login)).collect()
    };
    people.retain(|(id, login)| is_credited(*id, login) && !is_developer(*id));

    people
}

pub async fn is_contributor(id: i64) -> bool {
    is_developer(id) || people().await.iter().any(|(person, _)| *person == id)
}

async fn overrides_for(ids: &[i64]) -> Vec<ContributorCreditOverride> {
    ContributorCreditOverride::query()
        .filter(ContributorCreditOverride::github_id.is_in(ids))
        .get()
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the contributor credit overrides"))
        .unwrap_or_default()
}

/// Replaces what a credit shows with whatever a reviewer approved
async fn apply(credit: &mut Value, approved: &ContributorCreditOverride) {
    if let Some(name) = &approved.display_name {
        credit["name"] = json!(name);
    }
    if let Some(url) = &approved.url {
        credit["url"] = json!(url);
    }
    if let Some(uri) = &approved.avatar_url
        && let Ok(Some(avatar)) = avatars::resolve_uri(uri).await
    {
        credit["avatarUrl"] = json!(avatar);
    }
}

/// The "Developed by" credit: the main developer's GitHub profile, with whatever was approved for them on top. Without a main
/// developer it is the site's own link and picture.
pub async fn developer() -> Value {
    let config = laravel::config();
    let settings = config.section::<services::Github>();
    let Some(id) = settings.developer_id.parse::<i64>().ok().filter(|id| *id > 0) else {
        let site = config.section::<Site>();

        return json!({ "name": null, "url": site.developer_url, "avatarUrl": site.developer_avatar_url });
    };

    let linked = GithubUser::first_where(GithubUser::id.eq(id))
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the main developer's GitHub account"))
        .ok()
        .flatten();
    let login = linked.map_or_else(|| settings.developer_login.clone(), |account| account.login);
    // The name stays the site's own until another one is approved
    let mut credit = display(id, &login, None);
    if let Some(approved) = overrides_for(&[id]).await.first() {
        apply(&mut credit, approved).await;
    }

    credit
}

/// The credits a person can change from their profile: one for each GitHub account they linked that is credited
pub async fn credits_of(user: &User) -> laravel::Result<Vec<Value>> {
    let mut credits = Vec::new();
    for account in user.github_users().order_by(GithubUser::login.asc()).get().await? {
        if !is_contributor(account.id).await {
            continue;
        }

        let approved = match overrides_for(&[account.id]).await.into_iter().next() {
            Some(row) => {
                let avatar = row.avatar_url.as_deref().and_then(avatars::parse_uri);
                json!({
                    "displayName": row.display_name,
                    "avatarProvider": avatar.map(|(provider, _)| provider),
                    "avatarId": avatar.map(|(_, id)| id),
                    "url": row.url,
                    "hide": row.hide,
                })
            }
            None => Value::Null,
        };
        let proposal = match ContributorCreditOverrideProposal::first_where(
            ContributorCreditOverrideProposal::github_id.eq(account.id),
        )
        .await?
        {
            Some(row) => {
                let avatar = row.avatar_url.as_deref().and_then(avatars::parse_uri);
                json!({
                    "displayName": row.display_name,
                    "avatarProvider": avatar.map(|(provider, _)| provider),
                    "avatarId": avatar.map(|(_, id)| id),
                    "url": row.url,
                    "rejectedAt": row.rejected_at.map(|at| at.to_string()),
                })
            }
            None => Value::Null,
        };

        let mut credit = account.for_display();
        credit["isDeveloper"] = json!(is_developer(account.id));
        credit["override"] = approved;
        credit["proposal"] = proposal;
        credits.push(credit);
    }

    Ok(credits)
}

/// The contributor credits as they are shown: with the current name of everyone who linked their account, and whatever a
/// reviewer approved
pub async fn contributors() -> Vec<Value> {
    let people = people().await;
    let ids: Vec<i64> = people.iter().map(|(id, _)| *id).collect();
    let linked = GithubUser::query()
        .filter(GithubUser::id.is_in(&ids))
        .get()
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the linked GitHub accounts"))
        .unwrap_or_default();

    let overrides = overrides_for(&ids).await;

    let mut credits = Vec::new();
    for (id, login) in &people {
        let mut credit = match linked.iter().find(|account| account.id == *id) {
            Some(account) => account.for_display(),
            None => display(*id, login, None),
        };
        if let Some(approved) = overrides.iter().find(|row| row.github_id == *id) {
            if approved.hide {
                continue;
            }
            apply(&mut credit, approved).await;
        }
        credits.push(credit);
    }

    credits
}

/// Replaces the stored contributors with who has commits on the repository's default branch. Nothing is changed unless every
/// page could be read and someone is left to credit, so an outage does not empty the credits.
pub async fn refresh_contributors() -> laravel::Result<usize> {
    let mut found = Vec::new();
    for page in 1.. {
        let people: Vec<Value> = client::get(format!("{CONTRIBUTORS_URL}?per_page=100&page={page}"))
            .accept("application/vnd.github+json")
            .user_agent("HammerTime")
            .ensure_successful()
            .await?
            .json()?;
        let last_page = people.len() < 100;
        for person in people {
            let (Some(id), Some(login), Some(contributions)) = (
                person["id"].as_i64(),
                person["login"].as_str(),
                person["contributions"].as_i64(),
            ) else {
                continue;
            };
            if person["type"] == "User" && is_credited(id, login) && !is_developer(id) {
                found.push((id, login.to_owned(), contributions));
            }
        }
        if last_page {
            break;
        }
    }
    if found.is_empty() {
        return Ok(0);
    }

    let count = found.len();
    db::transaction(async |_| {
        GithubContributor::query().delete().await?;
        for (id, login, contributions) in &found {
            create!(GithubContributor {
                id: *id,
                login: login.clone(),
                contributions: *contributions
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(count)
}

/// Asks GitHub for the current login and name of every linked account. One failing account does not stop the others.
pub async fn refresh_linked_accounts() -> laravel::Result<usize> {
    let mut refreshed = 0;
    for mut account in GithubUser::query().get().await? {
        let response: laravel::Result<Value> = async {
            Ok(client::get(format!("https://api.github.com/user/{}", account.id))
                .accept("application/vnd.github+json")
                .user_agent("HammerTime")
                .ensure_successful()
                .await?
                .json()?)
        }
        .await;
        let user = match response {
            Ok(user) => user,
            Err(error) => {
                tracing::warn!(%error, id = account.id, "could not refresh a GitHub account");
                continue;
            }
        };
        let Some(login) = user["login"].as_str() else {
            continue;
        };

        let login = login.to_owned();
        let name = user["name"].as_str().map(str::to_owned);
        update!(account { login, name }).await?;
        refreshed += 1;
    }

    Ok(refreshed)
}
