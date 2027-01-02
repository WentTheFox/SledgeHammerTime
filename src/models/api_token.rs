use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

/// The ability that lets a token call the endpoints meant for the Discord bot
pub const BOT_ENDPOINTS: &str = "bot-endpoints";

/// What the PHP app calls a user in the polymorphic owner column
pub const USER_TYPE: &str = "App\\Models\\User";

/// A bearer token for a program, in the table and format of the PHP app's Sanctum tokens, so a token works in both apps. Only a
/// hash of the secret is stored, so a token can be shown once, when it is created.
#[model(table = "personal_access_tokens")]
pub struct ApiToken {
    pub id: i64,
    pub tokenable_type: String,
    pub tokenable_id: Uuid,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    /// A JSON list of ability names
    pub abilities: Option<String>,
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

    pub fn encode_abilities<S: AsRef<str>>(abilities: &[S]) -> String {
        let abilities: Vec<&str> = abilities.iter().map(AsRef::as_ref).collect();

        serde_json::json!(abilities).to_string()
    }

    pub fn ability_names(&self) -> Vec<String> {
        self.abilities
            .as_deref()
            .and_then(|abilities| serde_json::from_str(abilities).ok())
            .unwrap_or_default()
    }

    pub fn can(&self, ability: &str) -> bool {
        self.ability_names().iter().any(|a| a == ability || a == "*")
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().timestamp())
    }

    /// Splits `id|secret`, the form a token is handed out in
    pub fn parse(token: &str) -> Option<(i64, &str)> {
        let (id, secret) = token.split_once('|')?;

        Some((id.parse().ok()?, secret)).filter(|(_, secret)| !secret.is_empty())
    }
}
