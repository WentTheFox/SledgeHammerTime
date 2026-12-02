use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

/// A translator's account on Crowdin
#[model]
pub struct CrowdinUser {
    /// Crowdin's own user ID
    pub id: i64,
    pub username: String,
    pub full_name: Option<String>,
    pub avatar_url: Option<String>,
    pub user_id: Option<i64>,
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
    pub id: i64,
    pub project_id: i64,
    pub crowdin_user_id: i64,
    pub language_code: String,
    pub translated: i32,
    pub approved: i32,
    pub voted: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub crowdin_user: BelongsTo<CrowdinUser>,
}

/// How much of the project one language has translated and approved, in percent
#[model(table = "translation_progress")]
pub struct TranslationProgress {
    pub id: i64,
    pub project_id: i64,
    pub language_code: String,
    pub translation: i32,
    pub approval: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
