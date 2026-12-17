use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{CrowdinUser, DiscordUser, GithubUser};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: Option<String>,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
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

impl User {
    /// The account the bot's tokens belong to, which no one logs in with
    pub fn is_console(&self) -> bool {
        self.name == "Console" && self.email.is_none()
    }

    /// What the frontend knows about the person who is logged in
    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({ "id": self.id, "name": self.name, "hiddenFormats": self.hidden_formats })
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
