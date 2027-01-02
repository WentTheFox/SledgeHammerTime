use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A translator's account on Crowdin
#[model]
pub struct CrowdinUser {
    /// Crowdin's own user ID
    pub id: i64,
    pub username: String,
    pub full_name: Option<String>,
    pub avatar_url: Option<String>,
    pub user_id: Option<Uuid>,
    /// Encrypted
    #[serde(skip)]
    pub access_token: Option<String>,
    #[serde(skip)]
    pub refresh_token: Option<String>,
    pub scopes: Option<String>,
    pub token_expires: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl CrowdinUser {
    pub fn profile_url(&self) -> String {
        format!("https://crowdin.com/profile/{}", self.username)
    }

    pub fn for_display(&self) -> serde_json::Value {
        serde_json::json!({
            "id": self.id,
            "username": self.username,
            "fullName": self.full_name,
            "url": self.profile_url(),
            "avatarUrl": self.avatar_url,
        })
    }
}

/// What one person contributed to one language of one Crowdin project
#[model]
pub struct Translator {
    #[key]
    pub id: Uuid,
    pub project_id: i64,
    pub crowdin_user_id: i64,
    pub language_code: String,
    pub translated: i32,
    pub approved: i32,
    pub voted: i32,
    /// Left out of the credits. Kept here because the credit override that asked for it goes with the website account.
    #[default]
    pub hide: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub crowdin_user: BelongsTo<CrowdinUser>,
}

/// How much of the project one language has translated and approved, in percent
#[model(table = "translation_progress")]
pub struct TranslationProgress {
    #[key]
    pub id: Uuid,
    pub project_id: i64,
    pub language_code: String,
    pub translation: i16,
    pub approval: i16,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// What a translator wants shown in the credits of one language instead of their Crowdin profile
#[model(table = "translation_credit_overrides")]
pub struct TranslationCreditOverride {
    #[key]
    pub id: Uuid,
    pub crowdin_user_id: i64,
    pub language_code: String,
    pub created_by: Uuid,
    pub approved_by: Option<Uuid>,
    pub approved_at: Option<Timestamp>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub url: Option<String>,
    #[default]
    pub hide: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TranslationCreditOverride {
    /// Nothing is overridden, so the override has no reason to exist
    pub fn is_blank(&self) -> bool {
        self.display_name.as_deref().is_none_or(str::is_empty)
            && self.avatar_url.as_deref().is_none_or(str::is_empty)
            && self.url.as_deref().is_none_or(str::is_empty)
            && !self.hide
    }
}

/// A change to the credits of one language that waits for a reviewer
#[model(table = "translation_credit_override_proposals")]
pub struct TranslationCreditOverrideProposal {
    #[key]
    pub id: Uuid,
    pub crowdin_user_id: i64,
    pub language_code: String,
    pub proposed_by: Uuid,
    pub rejected_by: Option<Uuid>,
    pub rejected_at: Option<Timestamp>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
