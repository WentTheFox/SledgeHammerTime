use laravel::model::model;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// The ability that lets a token call the endpoints meant for the Discord bot
pub const BOT_ENDPOINTS: &str = "bot-endpoints";

/// A bearer token for a program. Only a hash of the secret is stored, so a token can be shown once, when it is created.
#[model(table = "api_tokens")]
pub struct ApiToken {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub abilities: serde_json::Value,
    /// The account a key acts as, which only the keys people create for themselves have
    pub discord_user_id: Option<i64>,
    pub expires_at: Option<Timestamp>,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    pub fn hash(secret: &str) -> String {
        hex::encode(Sha256::digest(secret))
    }

    pub fn can(&self, ability: &str) -> bool {
        self.abilities
            .as_array()
            .is_some_and(|abilities| abilities.iter().any(|a| a == ability || a == "*"))
    }

    /// Splits `id|secret`, the form a token is handed out in
    pub fn parse(token: &str) -> Option<(i64, &str)> {
        let (id, secret) = token.split_once('|')?;

        Some((id.parse().ok()?, secret)).filter(|(_, secret)| !secret.is_empty())
    }
}
