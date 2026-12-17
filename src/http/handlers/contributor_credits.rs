//! How a code contributor appears in the credits. Anything new that would be shown waits for a reviewer; hiding and taking
//! values away apply at once, like with translator credits.

use laravel::auth::Auth;
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::InvalidInput;
use laravel_rust_i18n::laravel::__;

use crate::http::handlers::credit_overrides::{self, OverrideInput};
use crate::models::{ContributorCreditOverride, ContributorCreditOverrideProposal, GithubUser, User};
use crate::support::{avatars, github, page_cache};

#[derive(Debug, PartialEq, Eq)]
struct Values {
    display_name: Option<String>,
    avatar_url: Option<String>,
    url: Option<String>,
}

impl Values {
    fn adds_to(&self, stored: &Self) -> bool {
        let is_new = |submitted: &Option<String>, stored: &Option<String>| submitted.is_some() && submitted != stored;

        is_new(&self.display_name, &stored.display_name)
            || is_new(&self.avatar_url, &stored.avatar_url)
            || is_new(&self.url, &stored.url)
    }
}

async fn owned_account(auth: &Auth<User>, github_id: i64) -> laravel::Result<(User, GithubUser)> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    let Some(account) = GithubUser::first_where(GithubUser::id.eq(github_id) & GithubUser::user_id.eq(user.id)).await?
    else {
        laravel::abort!(403);
    };

    Ok((user, account))
}

async fn find_override(github_id: i64) -> laravel::Result<Option<ContributorCreditOverride>> {
    ContributorCreditOverride::first_where(ContributorCreditOverride::github_id.eq(github_id)).await
}

async fn find_proposal(github_id: i64) -> laravel::Result<Option<ContributorCreditOverrideProposal>> {
    ContributorCreditOverrideProposal::first_where(ContributorCreditOverrideProposal::github_id.eq(github_id)).await
}

async fn drop_proposal(github_id: i64) -> laravel::Result<()> {
    if let Some(proposal) = find_proposal(github_id).await? {
        proposal.delete().await?;
    }

    Ok(())
}

async fn store(
    user: Uuid,
    github_id: i64,
    existing: Option<ContributorCreditOverride>,
    values: Values,
    hide: bool,
) -> laravel::Result<()> {
    let Values {
        display_name,
        avatar_url,
        url,
    } = values;
    let blank = display_name.is_none() && avatar_url.is_none() && url.is_none() && !hide;

    match existing {
        Some(row) if blank => row.delete().await?,
        Some(mut row) => {
            update!(row {
                display_name,
                avatar_url,
                url,
                hide
            })
            .await?;
        }
        None if blank => {}
        None => {
            create!(ContributorCreditOverride {
                github_id,
                created_by: user,
                display_name,
                avatar_url,
                url,
                hide,
                ..
            })
            .await?;
        }
    }

    page_cache::clear().await?;

    Ok(())
}

pub async fn upsert(
    Params(github_id): Params<i64>,
    auth: Auth<User>,
    Valid(form): Valid<OverrideInput>,
) -> laravel::Result<Redirect> {
    let (user, account) = owned_account(&auth, github_id).await?;
    if !github::is_contributor(github_id).await {
        laravel::abort!(403);
    }

    let avatar_url = match (form.avatar_provider.as_deref(), form.avatar_id.as_deref()) {
        (Some(provider), Some(id)) if !provider.is_empty() && !id.is_empty() => {
            let uri = avatars::build_uri(provider, id);
            if let Err(message) = avatars::validate(&user, &uri).await? {
                let mut errors = InvalidInput::new();
                errors.add("avatar_id", message);

                return Err(errors.into());
            }

            Some(uri)
        }
        _ => None,
    };
    let submitted = Values {
        display_name: form.display_name.filter(|name| !name.is_empty()),
        avatar_url,
        url: form.url.filter(|url| !url.is_empty()),
    };
    // The main developer's credit is the site's own "Developed by" line, which is always there
    let hide = form.hide.unwrap_or(false) && !github::is_developer(github_id);

    let existing = find_override(github_id).await?;
    let stored = Values {
        display_name: existing.as_ref().and_then(|row| row.display_name.clone()),
        avatar_url: existing.as_ref().and_then(|row| row.avatar_url.clone()),
        url: existing.as_ref().and_then(|row| row.url.clone()),
    };

    if submitted == stored {
        if hide != existing.as_ref().is_some_and(|row| row.hide) {
            store(user.id, github_id, existing, submitted, hide).await?;
        }

        return Ok(Redirect::back());
    }

    if !submitted.adds_to(&stored) {
        drop_proposal(github_id).await?;
        store(user.id, github_id, existing, submitted, hide).await?;

        return Ok(Redirect::back());
    }

    let pending = find_proposal(github_id).await?;
    if pending.as_ref().is_some_and(|proposal| proposal.rejected_at.is_none()) {
        let mut errors = InvalidInput::new();
        errors.add("proposal", __("validation.custom.proposal_pending", &[]));

        return Err(errors.into());
    }

    db::transaction(async |_| {
        // A new row, and with it a new ID, so the buttons on an earlier announcement stop working
        drop_proposal(github_id).await?;
        let proposal = create!(ContributorCreditOverrideProposal {
            github_id,
            proposed_by: user.id,
            display_name: submitted.display_name.as_deref(),
            avatar_url: submitted.avatar_url.as_deref(),
            url: submitted.url.as_deref(),
            ..
        })
        .await?;

        credit_overrides::announce_contributor(&proposal, &account).await
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(github_id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    owned_account(&auth, github_id).await?;

    drop_proposal(github_id).await?;
    if let Some(row) = find_override(github_id).await? {
        row.delete().await?;
        page_cache::clear().await?;
    }

    Ok(Redirect::back())
}

pub async fn cancel_proposal(Params(github_id): Params<i64>, auth: Auth<User>) -> laravel::Result<Redirect> {
    owned_account(&auth, github_id).await?;

    drop_proposal(github_id).await?;

    Ok(Redirect::back())
}
