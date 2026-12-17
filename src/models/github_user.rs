use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

/// A GitHub account that is linked to someone's HammerTime account. Unlinking deletes it, nothing else needs the row.
#[model]
pub struct GithubUser {
    /// GitHub's own user ID, which stays the same when the person renames themselves
    pub id: i64,
    pub login: String,
    pub name: Option<String>,
    pub user_id: Uuid,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl GithubUser {
    pub fn for_display(&self) -> serde_json::Value {
        crate::support::github::display(self.id, &self.login, self.name.as_deref())
    }
}
