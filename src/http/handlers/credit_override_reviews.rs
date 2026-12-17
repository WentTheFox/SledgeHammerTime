use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde_json::json;

use crate::models::{
    ContributorCreditOverride, ContributorCreditOverrideProposal, DiscordUser, TranslationCreditOverride,
    TranslationCreditOverrideProposal, User,
};
use crate::support::{crowdin, page_cache};

/// The bot's buttons only carry the ID, which is a translator's or a code contributor's proposal
enum Proposal {
    Translator(TranslationCreditOverrideProposal),
    Contributor(ContributorCreditOverrideProposal),
}

async fn find(id: Uuid) -> laravel::Result<Option<Proposal>> {
    if let Some(proposal) =
        TranslationCreditOverrideProposal::first_where(TranslationCreditOverrideProposal::id.eq(id)).await?
    {
        return Ok(Some(Proposal::Translator(proposal)));
    }

    Ok(
        ContributorCreditOverrideProposal::first_where(ContributorCreditOverrideProposal::id.eq(id))
            .await?
            .map(Proposal::Contributor),
    )
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, Enum)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    Approve,
    Reject,
}

/// The Discord account of the reviewer who pressed the button
#[laravel::input]
#[validate(anyone)]
pub struct Approver {
    #[validate(required)]
    pub id: Option<i64>,
}

// The route is behind the bot's token guard
#[laravel::input]
#[validate(anyone)]
pub struct Review {
    #[validate(required)]
    pub decision: Option<Decision>,
    #[validate(required)]
    pub approver: Option<Approver>,
}

/// The bot reports a reviewer's decision on a proposed change to the translation credits
pub async fn store(
    Params(proposal_id): Params<Uuid>,
    Valid(review): Valid<Review>,
) -> laravel::Result<Json<serde_json::Value>> {
    let (Some(decision), Some(approver)) = (review.decision, review.approver) else {
        laravel::abort!(422);
    };
    let Some(proposal) = find(proposal_id).await? else {
        laravel::abort!(404);
    };

    let reviewer = match DiscordUser::first_where(DiscordUser::id.eq(approver.id.unwrap_or_default())).await? {
        Some(discord_user) => match discord_user.user_id {
            Some(user_id) => User::first_where(User::id.eq(user_id)).await?,
            None => None,
        },
        None => None,
    };
    let Some(reviewer) = reviewer.filter(|user| user.horizon_access) else {
        return Ok(Json(
            json!({ "success": false, "message": "You do not have permission to review credit overrides" }),
        ));
    };

    let (rejected_by, rejected_at) = (reviewer.id, laravel::now());
    match (decision, proposal) {
        (Decision::Approve, Proposal::Translator(proposal)) => {
            approve(proposal, &reviewer).await?;
            crowdin::invalidate_cache().await?;
        }
        (Decision::Approve, Proposal::Contributor(proposal)) => {
            approve_contributor(proposal, &reviewer).await?;
            page_cache::clear().await?;
        }
        (Decision::Reject, Proposal::Translator(mut proposal)) => {
            update!(proposal {
                rejected_by,
                rejected_at
            })
            .await?;
        }
        (Decision::Reject, Proposal::Contributor(mut proposal)) => {
            update!(proposal {
                rejected_by,
                rejected_at
            })
            .await?;
        }
    }

    Ok(Json(json!({ "success": true })))
}

/// An approved proposal becomes the override of its language, and an empty one removes the override
async fn approve(proposal: TranslationCreditOverrideProposal, reviewer: &User) -> laravel::Result<()> {
    let existing = TranslationCreditOverride::first_where(
        TranslationCreditOverride::crowdin_user_id.eq(proposal.crowdin_user_id)
            & TranslationCreditOverride::language_code.eq(&proposal.language_code),
    )
    .await?;
    let is_blank = proposal.display_name.is_none() && proposal.avatar_url.is_none() && proposal.url.is_none();

    match (existing, is_blank) {
        (Some(row), true) => {
            if row.hide {
                crowdin::set_credit_hidden(row.crowdin_user_id, &row.language_code, false).await?;
            }
            row.delete().await?
        }
        (None, true) => {}
        (existing, false) => {
            let (display_name, avatar_url, url) = (
                proposal.display_name.clone(),
                proposal.avatar_url.clone(),
                proposal.url.clone(),
            );
            let (created_by, approved_by, approved_at) = (proposal.proposed_by, reviewer.id, laravel::now());

            match existing {
                Some(mut row) => {
                    update!(row {
                        created_by,
                        approved_by,
                        approved_at,
                        display_name,
                        avatar_url,
                        url
                    })
                    .await?;
                }
                None => {
                    create!(TranslationCreditOverride {
                        crowdin_user_id: proposal.crowdin_user_id,
                        language_code: proposal.language_code.as_str(),
                        created_by,
                        approved_by,
                        approved_at,
                        display_name,
                        avatar_url,
                        url,
                        ..
                    })
                    .await?;
                }
            }
        }
    }

    proposal.delete().await
}

async fn approve_contributor(proposal: ContributorCreditOverrideProposal, reviewer: &User) -> laravel::Result<()> {
    let existing =
        ContributorCreditOverride::first_where(ContributorCreditOverride::github_id.eq(proposal.github_id)).await?;
    let (display_name, avatar_url, url) = (
        proposal.display_name.clone(),
        proposal.avatar_url.clone(),
        proposal.url.clone(),
    );
    let (created_by, approved_by, approved_at) = (proposal.proposed_by, reviewer.id, laravel::now());

    match existing {
        Some(mut row) => {
            update!(row {
                created_by,
                approved_by,
                approved_at,
                display_name,
                avatar_url,
                url
            })
            .await?;
        }
        None => {
            create!(ContributorCreditOverride {
                github_id: proposal.github_id,
                created_by,
                approved_by,
                approved_at,
                display_name,
                avatar_url,
                url,
                ..
            })
            .await?;
        }
    }

    proposal.delete().await
}
