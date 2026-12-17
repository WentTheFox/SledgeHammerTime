use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::db;
use laravel::http::client;
use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::config::services;
use crate::models::{GithubContributor, GithubUser};

const CONTRIBUTORS_URL: &str = "https://api.github.com/repos/WentTheFox/SledgeHammerTime/contributors";

/// Shown until the first sync with GitHub has run
const INITIAL_CONTRIBUTORS: [(i64, &str); 2] = [(210107275, "Jackappleteam"), (65928584, "thatkev")];

/// The developer, who has a credit of their own, then crowdin-bot and claude, which GitHub reports as ordinary users
const NEVER_CREDITED: [i64; 3] = [81_610_442, 58_779_643, 81_847];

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

/// The contributor credits, with the current name of everyone who linked their account
pub async fn contributors() -> Vec<Value> {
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
    people.retain(|(id, login)| is_credited(*id, login));

    let ids: Vec<i64> = people.iter().map(|(id, _)| *id).collect();
    let linked = GithubUser::query()
        .filter(GithubUser::id.is_in(&ids))
        .get()
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the linked GitHub accounts"))
        .unwrap_or_default();

    people
        .iter()
        .map(|(id, login)| match linked.iter().find(|account| account.id == *id) {
            Some(account) => account.for_display(),
            None => display(*id, login, None),
        })
        .collect()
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
            if person["type"] == "User" && is_credited(id, login) {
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
