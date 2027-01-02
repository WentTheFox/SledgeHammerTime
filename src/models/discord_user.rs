use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::User;

/// A Discord account, which is how people log in and what the bot's settings belong to
#[model]
pub struct DiscordUser {
    /// Discord's snowflake, which the bot uses as well
    pub id: i64,
    pub name: String,
    pub discriminator: String,
    pub display_name: Option<String>,
    pub avatar: Option<String>,
    pub user_id: Option<Uuid>,
    /// What the account was linked with, encrypted, which the provider is told to forget when it is unlinked
    #[serde(skip)]
    pub access_token: Option<String>,
    #[serde(skip)]
    pub refresh_token: Option<String>,
    pub scopes: Option<String>,
    pub token_expires: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

impl DiscordUser {
    /// The name people know the account by: the display name, or the handle (with its discriminator on the old system)
    pub fn public_name(&self) -> String {
        match (&self.display_name, self.discriminator.trim()) {
            (Some(name), _) => name.clone(),
            (None, "0" | "") => self.name.clone(),
            (None, discriminator) => format!("{}#{discriminator}", self.name),
        }
    }

    pub fn avatar_url(&self) -> String {
        match &self.avatar {
            Some(hash) if !hash.is_empty() => {
                let extension = if hash.starts_with("a_") { "gif" } else { "png" };

                format!("https://cdn.discordapp.com/avatars/{}/{hash}.{extension}", self.id)
            }
            _ => {
                // Accounts on the new username system pick a default avatar from their ID, the old ones from their number
                let index = if self.discriminator.trim() == "0" {
                    (self.id >> 22) % 6
                } else {
                    self.discriminator.trim().parse::<i64>().unwrap_or_default() % 5
                };

                format!("https://cdn.discordapp.com/embed/avatars/{index}.png")
            }
        }
    }

    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id.to_string(),
            "name": self.public_name(),
            "avatarUrl": self.avatar_url(),
            "discriminator": self.discriminator,
        })
    }
}

#[factory(DiscordUser)]
pub struct DiscordUserFactory;

impl DiscordUserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<DiscordUser> {
        create!(DiscordUser {
            id: fake.unique().number(1_000_000_000_000_000..9_000_000_000_000_000_i64),
            name: fake.word(),
            discriminator: "0",
        })
    }
}
