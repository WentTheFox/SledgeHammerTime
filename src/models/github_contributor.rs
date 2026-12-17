use laravel::model::model;
use laravel::time::Timestamp;

/// Someone with commits in the repository, as of the last sync with GitHub
#[model]
pub struct GithubContributor {
    pub id: i64,
    pub login: String,
    pub contributions: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
