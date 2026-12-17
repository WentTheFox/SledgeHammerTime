use laravel::auth::social::{self, Driver, Profile, Tokens};
use laravel::http::client;
use laravel::model::update;
use serde_json::{Value, json};

use crate::models::GithubUser;

/// Everyone besides the developer who has contributed code, by GitHub user ID. Add new contributors here. The login is what is
/// shown until the person links their GitHub account.
const CONTRIBUTORS: [(i64, &str); 2] = [(210107275, "Jackappleteam"), (65928584, "thatkev")];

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
    let ids = CONTRIBUTORS.map(|(id, _)| id).to_vec();
    let linked = GithubUser::query()
        .filter(GithubUser::id.is_in(&ids))
        .get()
        .await
        .inspect_err(|error| tracing::warn!(%error, "could not load the linked GitHub accounts"))
        .unwrap_or_default();

    CONTRIBUTORS
        .iter()
        .map(|(id, login)| match linked.iter().find(|account| account.id == *id) {
            Some(account) => account.for_display(),
            None => display(*id, login, None),
        })
        .collect()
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
