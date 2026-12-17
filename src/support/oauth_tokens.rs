use laravel::auth::social::Token;
use laravel::crypt;
use laravel::time::Timestamp;

/// An OAuth token as the `discord_users` and `crowdin_users` tables hold it, which is how the PHP app stores it too: the two
/// secrets encrypted with the app key, each on its own.
pub struct StoredToken {
    pub access: Option<String>,
    pub refresh: Option<String>,
    pub scopes: Option<String>,
    pub expires: Option<Timestamp>,
}

impl StoredToken {
    pub fn from(token: &Token) -> laravel::Result<Self> {
        let scopes: String = token.scopes.join(" ").chars().take(128).collect();

        Ok(Self {
            access: Some(crypt::encrypt_string(&token.access)?),
            refresh: token.refresh.as_deref().map(crypt::encrypt_string).transpose()?,
            scopes: Some(scopes),
            expires: token.expires_at,
        })
    }
}
