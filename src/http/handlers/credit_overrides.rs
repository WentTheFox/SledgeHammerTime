use laravel::auth::Auth;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel_rust_i18n::laravel::__;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::services::CreditsReview;
use crate::models::{
    ContributorCreditOverrideProposal, CrowdinUser, GithubUser, TranslationCreditOverride,
    TranslationCreditOverrideProposal, User,
};
use crate::support::discord_component_embed::escape_markdown;
use crate::support::{avatars, crowdin};

/// The path names the translator's Crowdin account and the language the credit is for
#[derive(Deserialize)]
pub struct OverrideParams {
    crowdin_user: i64,
    language_code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OverrideInput {
    #[validate(max_length(255))]
    pub display_name: Option<String>,
    pub avatar_provider: Option<String>,
    pub avatar_id: Option<String>,
    #[validate(url, max_length(255))]
    pub url: Option<String>,
    pub hide: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CopyInput {
    #[validate(required, max_length(255))]
    pub source_language: String,
}

/// What the translator submitted, compared the way the credits compare it: empty text is the same as nothing
#[derive(Clone, Debug, PartialEq, Eq)]
struct Submission {
    display_name: Option<String>,
    avatar_url: Option<String>,
    url: Option<String>,
    hide: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Change {
    /// Nothing differs from what is stored
    Nothing,
    /// Only the translator's wish to be left out of the credits changed, which needs no review
    Hide(bool),
    /// Fields were only taken away, which needs no review either
    Removal,
    /// Everything was cleared
    Clear,
    /// Something new is shown, so a reviewer has to approve it
    Proposal,
}

fn present(value: &Option<String>) -> Option<&str> {
    value.as_deref().filter(|value| !value.is_empty())
}

fn decide(submitted: &Submission, existing: Option<&TranslationCreditOverride>) -> Change {
    let stored =
        |field: fn(&TranslationCreditOverride) -> &Option<String>| existing.and_then(|row| present(field(row)));
    let stored_name = stored(|row| &row.display_name);
    let stored_avatar = stored(|row| &row.avatar_url);
    let stored_url = stored(|row| &row.url);
    let stored_hide = existing.is_some_and(|row| row.hide);

    let same_fields = present(&submitted.display_name) == stored_name
        && present(&submitted.avatar_url) == stored_avatar
        && present(&submitted.url) == stored_url;

    if same_fields && submitted.hide == stored_hide {
        return Change::Nothing;
    }
    if same_fields {
        return Change::Hide(submitted.hide);
    }

    let is_new = |submitted: &Option<String>, stored: Option<&str>| {
        present(submitted).is_some_and(|value| Some(value) != stored)
    };
    let adds_something = is_new(&submitted.display_name, stored_name)
        || is_new(&submitted.avatar_url, stored_avatar)
        || is_new(&submitted.url, stored_url);

    if existing.is_some() && !adds_something {
        return Change::Removal;
    }
    if present(&submitted.display_name).is_none()
        && present(&submitted.avatar_url).is_none()
        && present(&submitted.url).is_none()
    {
        return Change::Clear;
    }

    Change::Proposal
}

async fn owned_crowdin_user(auth: &Auth<User>, id: i64) -> laravel::Result<User> {
    let Some(user) = auth.user().await? else {
        laravel::abort!(401);
    };
    if CrowdinUser::first_where(CrowdinUser::id.eq(id) & CrowdinUser::user_id.eq(user.id))
        .await?
        .is_none()
    {
        laravel::abort!(403);
    }

    Ok(user)
}

async fn find_override(
    crowdin_user_id: i64,
    language_code: &str,
) -> laravel::Result<Option<TranslationCreditOverride>> {
    TranslationCreditOverride::first_where(
        TranslationCreditOverride::crowdin_user_id.eq(crowdin_user_id)
            & TranslationCreditOverride::language_code.eq(language_code),
    )
    .await
}

async fn find_proposal(
    crowdin_user_id: i64,
    language_code: &str,
) -> laravel::Result<Option<TranslationCreditOverrideProposal>> {
    TranslationCreditOverrideProposal::first_where(
        TranslationCreditOverrideProposal::crowdin_user_id.eq(crowdin_user_id)
            & TranslationCreditOverrideProposal::language_code.eq(language_code),
    )
    .await
}

async fn drop_proposal(crowdin_user_id: i64, language_code: &str) -> laravel::Result<()> {
    if let Some(proposal) = find_proposal(crowdin_user_id, language_code).await? {
        proposal.delete().await?;
    }

    Ok(())
}

/// Stores what the override should become, or removes it when nothing is overridden any more
async fn save_or_remove(mut row: TranslationCreditOverride, wanted: Submission) -> laravel::Result<()> {
    let blank = present(&wanted.display_name).is_none()
        && present(&wanted.avatar_url).is_none()
        && present(&wanted.url).is_none()
        && !wanted.hide;
    if blank {
        return row.delete().await;
    }

    let Submission {
        display_name,
        avatar_url,
        url,
        hide,
    } = wanted;
    update!(row {
        display_name,
        avatar_url,
        url,
        hide
    })
    .await
    .map(|_| ())
}

fn stored(row: &TranslationCreditOverride) -> Submission {
    Submission {
        display_name: row.display_name.clone(),
        avatar_url: row.avatar_url.clone(),
        url: row.url.clone(),
        hide: row.hide,
    }
}

pub async fn upsert(
    Params(params): Params<OverrideParams>,
    auth: Auth<User>,
    Valid(form): Valid<OverrideInput>,
) -> laravel::Result<Redirect> {
    let user = owned_crowdin_user(&auth, params.crowdin_user).await?;
    let language_code = params.language_code.as_str();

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
    let submitted = Submission {
        display_name: form.display_name.filter(|name| !name.is_empty()),
        avatar_url,
        url: form.url.filter(|url| !url.is_empty()),
        hide: form.hide.unwrap_or(false),
    };

    let existing = find_override(params.crowdin_user, language_code).await?;

    match decide(&submitted, existing.as_ref()) {
        Change::Nothing => return Ok(Redirect::back()),
        Change::Hide(hide) => match existing {
            Some(row) => {
                crowdin::set_credit_hidden(params.crowdin_user, language_code, hide).await?;
                let wanted = Submission { hide, ..stored(&row) };
                save_or_remove(row, wanted).await?;
            }
            None if hide => {
                crowdin::set_credit_hidden(params.crowdin_user, language_code, true).await?;
                create!(TranslationCreditOverride {
                    crowdin_user_id: params.crowdin_user,
                    language_code,
                    created_by: user.id,
                    hide: true,
                    ..
                })
                .await?;
            }
            None => {}
        },
        Change::Removal => {
            drop_proposal(params.crowdin_user, language_code).await?;
            if let Some(row) = existing {
                if row.hide != submitted.hide {
                    crowdin::set_credit_hidden(params.crowdin_user, language_code, submitted.hide).await?;
                }
                save_or_remove(row, submitted).await?;
            }
        }
        Change::Clear => {
            drop_proposal(params.crowdin_user, language_code).await?;
            if let Some(row) = existing {
                if row.hide {
                    crowdin::set_credit_hidden(params.crowdin_user, language_code, false).await?;
                }
                row.delete().await?;
            }
        }
        Change::Proposal => {
            if let Some(pending) = find_proposal(params.crowdin_user, language_code).await? {
                if pending.rejected_at.is_none() {
                    let mut errors = InvalidInput::new();
                    errors.add("proposal", __("validation.custom.proposal_pending", &[]));

                    return Err(errors.into());
                }
                pending.delete().await?;
            }

            let proposal = create!(TranslationCreditOverrideProposal {
                crowdin_user_id: params.crowdin_user,
                language_code,
                proposed_by: user.id,
                display_name: submitted.display_name.as_deref(),
                avatar_url: submitted.avatar_url.as_deref(),
                url: submitted.url.as_deref(),
                ..
            })
            .await?;

            announce(&proposal).await?;

            return Ok(Redirect::back());
        }
    }

    crowdin::invalidate_cache().await?;

    Ok(Redirect::back())
}

pub async fn copy(
    Params(params): Params<OverrideParams>,
    auth: Auth<User>,
    Valid(form): Valid<CopyInput>,
) -> laravel::Result<Redirect> {
    let user = owned_crowdin_user(&auth, params.crowdin_user).await?;
    let language_code = params.language_code.as_str();

    let Some(source) = find_override(params.crowdin_user, &form.source_language).await? else {
        let mut errors = InvalidInput::new();
        errors.add("source_language", __("validation.custom.no_source_override", &[]));

        return Err(errors.into());
    };

    match find_override(params.crowdin_user, language_code).await? {
        Some(target) => {
            if target.hide != source.hide {
                crowdin::set_credit_hidden(params.crowdin_user, language_code, source.hide).await?;
            }
            save_or_remove(target, stored(&source)).await?;
        }
        None => {
            if source.hide {
                crowdin::set_credit_hidden(params.crowdin_user, language_code, true).await?;
            }
            create!(TranslationCreditOverride {
                crowdin_user_id: params.crowdin_user,
                language_code,
                created_by: user.id,
                display_name: source.display_name.as_deref(),
                avatar_url: source.avatar_url.as_deref(),
                url: source.url.as_deref(),
                hide: source.hide,
                ..
            })
            .await?;
        }
    }
    drop_proposal(params.crowdin_user, language_code).await?;
    crowdin::invalidate_cache().await?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(params): Params<OverrideParams>, auth: Auth<User>) -> laravel::Result<Redirect> {
    owned_crowdin_user(&auth, params.crowdin_user).await?;

    drop_proposal(params.crowdin_user, &params.language_code).await?;
    if let Some(row) = find_override(params.crowdin_user, &params.language_code).await? {
        if row.hide {
            crowdin::set_credit_hidden(params.crowdin_user, &params.language_code, false).await?;
        }
        row.delete().await?;
    }
    crowdin::invalidate_cache().await?;

    Ok(Redirect::back())
}

pub async fn cancel_proposal(Params(params): Params<OverrideParams>, auth: Auth<User>) -> laravel::Result<Redirect> {
    owned_crowdin_user(&auth, params.crowdin_user).await?;

    drop_proposal(params.crowdin_user, &params.language_code).await?;

    Ok(Redirect::back())
}

async fn announce(proposal: &TranslationCreditOverrideProposal) -> laravel::Result<()> {
    let Some(crowdin_user) = CrowdinUser::first_where(CrowdinUser::id.eq(proposal.crowdin_user_id)).await? else {
        return Ok(());
    };
    let name = match &crowdin_user.full_name {
        Some(full_name) => format!("{} ({})", inline(full_name), inline(&crowdin_user.username)),
        None => inline(&crowdin_user.username),
    };
    let header = format!(
        "User: [{name}](<{}>)\nLanguage: {}",
        crowdin_user.profile_url(),
        proposal.language_code
    );

    send_for_review(Announcement {
        id: proposal.id,
        header,
        display_name: proposal.display_name.as_deref(),
        avatar_url: proposal.avatar_url.as_deref(),
        url: proposal.url.as_deref(),
    })
    .await
}

pub(crate) async fn announce_contributor(
    proposal: &ContributorCreditOverrideProposal,
    account: &GithubUser,
) -> laravel::Result<()> {
    let login = inline(&account.login);
    let name = match &account.name {
        Some(name) => format!("{} ({login})", inline(name)),
        None => login,
    };

    send_for_review(Announcement {
        id: proposal.id,
        header: format!(
            "User: [{name}](<https://github.com/{}>)\nCredit: Code contributions",
            account.login
        ),
        display_name: proposal.display_name.as_deref(),
        avatar_url: proposal.avatar_url.as_deref(),
        url: proposal.url.as_deref(),
    })
    .await
}

struct Announcement<'a> {
    id: laravel::str::Uuid,
    header: String,
    display_name: Option<&'a str>,
    avatar_url: Option<&'a str>,
    url: Option<&'a str>,
}

/// Posts a proposal to the reviewers' Discord channel, with the buttons the bot answers
async fn send_for_review(proposal: Announcement<'_>) -> laravel::Result<()> {
    let config = laravel::config();
    let settings = config.section::<CreditsReview>();
    let Some(webhook_url) = &settings.webhook_url else {
        tracing::warn!("the credits webhook URL is not configured, so the proposal waits without being announced");

        return Ok(());
    };

    let avatar = match proposal.avatar_url {
        Some(uri) => avatars::resolve_uri(uri).await?,
        None => None,
    };

    let mut lines = Vec::new();
    if let Some(display_name) = proposal.display_name {
        lines.push(format!("Display name: {}", inline(display_name)));
    }
    if let Some(url) = proposal.url {
        lines.push(format!("URL: {url}"));
    }
    if let (Some(uri), Some(avatar)) = (proposal.avatar_url, &avatar) {
        lines.push(format!("Avatar: <{avatar}> (from `{uri}`)"));
    }

    let instructions = match &settings.reviewer_role_id {
        Some(role) => {
            format!("<@&{role}> Please review this proposal and indicate your decision with the buttons below")
        }
        None => "Please review this proposal and indicate your decision with the buttons below".to_owned(),
    };

    // Discord's component types: 17 container, 10 text, 12 media gallery, 14 separator, 1 action row, 2 button
    let mut components: Vec<Value> = vec![json!({
        "type": 10,
        "content": format!("{}\n{}", proposal.header, lines.join("\n")),
    })];
    if let Some(avatar) = avatar {
        components.push(json!({ "type": 12, "items": [{ "media": { "url": avatar } }] }));
    }
    components.push(json!({ "type": 14, "divider": true, "spacing": 2 }));
    components.push(json!({ "type": 10, "content": instructions }));
    components.push(json!({
        "type": 1,
        "components": [
            { "type": 2, "custom_id": format!("approve-proposal:{}", proposal.id), "label": "Approve", "style": 3 },
            { "type": 2, "custom_id": format!("reject-proposal:{}", proposal.id), "label": "Reject", "style": 4 },
        ],
    }));

    client::post(format!("{webhook_url}?with_components=true"))
        .json(json!({
            "flags": 1 << 15,
            "allowed_mentions": { "parse": [], "roles": settings.reviewer_role_id.iter().collect::<Vec<_>>() },
            "components": [{ "type": 17, "components": components }],
        }))
        .ensure_successful()
        .await?;

    Ok(())
}

/// Text a person chose, kept on its line of the announcement and shown as it is written
fn inline(text: &str) -> String {
    escape_markdown(&text.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submission(name: Option<&str>, url: Option<&str>, hide: bool) -> Submission {
        Submission {
            display_name: name.map(str::to_owned),
            avatar_url: None,
            url: url.map(str::to_owned),
            hide,
        }
    }

    #[test]
    fn a_new_name_needs_review() {
        assert_eq!(decide(&submission(Some("Ada"), None, false), None), Change::Proposal);
    }

    #[test]
    fn blank_with_nothing_stored_is_nothing() {
        assert_eq!(decide(&submission(None, None, false), None), Change::Nothing);
    }

    #[test]
    fn hiding_alone_needs_no_review() {
        assert_eq!(decide(&submission(None, None, true), None), Change::Hide(true));
    }
}
