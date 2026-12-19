use laravel::auth::{Authenticatable, UserProvider};
use laravel::container::singleton;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::config::site::Site;
use crate::models::{CrowdinUser, DiscordUser, GithubUser};

#[model]
pub struct User {
    #[key]
    pub id: Uuid,
    pub name: String,
    /// The timestamp formats this person hides in the picker
    pub hidden_formats: Option<serde_json::Value>,
    /// May review proposed changes to the translation credits
    #[default]
    pub horizon_access: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub discord_users: HasMany<DiscordUser>,
    #[has_many]
    pub crowdin_users: HasMany<CrowdinUser>,
    #[has_many]
    pub github_users: HasMany<GithubUser>,
}

/// People log in through Discord only, so there is no password, and no remember-me cookie either
impl Authenticatable for User {
    type Id = Uuid;

    fn auth_id(&self) -> Uuid {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

#[singleton]
pub struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &Uuid) -> laravel::Result<Option<User>> {
        User::first_where(User::id.eq(*id)).await
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

impl User {
    /// The account the bot's tokens belong to, which no one logs in with
    pub fn is_console(&self) -> bool {
        laravel::config()
            .section::<Site>()
            .console_user_uuid
            .as_deref()
            .is_some_and(|id| id == self.id.to_string())
    }

    /// What the frontend knows about the person who is logged in
    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "name": self.name,
            "hiddenFormats": self.hidden_formats,
            "horizonAccess": self.horizon_access,
        })
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.first_name(),
        })
    }
}
