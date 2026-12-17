use laravel::model::model;
use laravel::str::Uuid;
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

/// What a code contributor wants shown in the credits instead of their GitHub profile
#[model(table = "contributor_credit_overrides")]
pub struct ContributorCreditOverride {
    #[key]
    pub id: Uuid,
    pub github_id: i64,
    pub created_by: Option<Uuid>,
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

/// A change to a code contributor's credit that waits for a reviewer
#[model(table = "contributor_credit_override_proposals")]
pub struct ContributorCreditOverrideProposal {
    #[key]
    pub id: Uuid,
    pub github_id: i64,
    pub proposed_by: Uuid,
    pub rejected_by: Option<Uuid>,
    pub rejected_at: Option<Timestamp>,
    pub display_name: Option<String>,
    pub avatar_url: Option<String>,
    pub url: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
