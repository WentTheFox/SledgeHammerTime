use laravel::db::seeder;
use laravel::model::{create, update};

use crate::models::{CrowdinUser, DiscordUser, TranslationCreditOverrideProposal, Translator, User};

const DEMO_CROWDIN_ID: i64 = 999_000_001;

/// For trying the credit review locally: the first person with a Discord account becomes a reviewer and a translator of German
/// with a proposal waiting for review. Safe to run again.
#[seeder]
pub async fn credit_review_demo() -> laravel::Result<()> {
    let Some(discord_user) = DiscordUser::query()
        .filter(DiscordUser::user_id.is_not_null())
        .first()
        .await?
    else {
        println!("Log in with Discord first, so there is somebody to make a reviewer.");

        return Ok(());
    };
    let Some(mut user) = User::first_where(User::id.eq(discord_user.user_id.unwrap_or_default())).await? else {
        return Ok(());
    };
    update!(user { horizon_access: true }).await?;

    if CrowdinUser::first_where(CrowdinUser::id.eq(DEMO_CROWDIN_ID))
        .await?
        .is_none()
    {
        create!(CrowdinUser {
            id: DEMO_CROWDIN_ID,
            username: "demo-translator",
            full_name: "Demo Translator",
            avatar_url: None::<&str>,
            user_id: user.id,
        })
        .await?;
        create!(Translator {
            project_id: 0,
            crowdin_user_id: DEMO_CROWDIN_ID,
            language_code: "de",
            translated: 12,
            approved: 4,
            voted: 0,
        })
        .await?;
    }

    let pending = TranslationCreditOverrideProposal::first_where(
        TranslationCreditOverrideProposal::crowdin_user_id.eq(DEMO_CROWDIN_ID),
    )
    .await?;
    let proposal = match pending {
        Some(proposal) => proposal,
        None => {
            create!(TranslationCreditOverrideProposal {
                crowdin_user_id: DEMO_CROWDIN_ID,
                language_code: "de",
                proposed_by: user.id,
                display_name: "Demo Countess",
                avatar_url: None::<&str>,
                url: None::<&str>,
                ..
            })
            .await?
        }
    };

    println!("Reviewer: {} (Discord {})", user.name, discord_user.id);
    println!("Proposal: {}", proposal.id);

    Ok(())
}
