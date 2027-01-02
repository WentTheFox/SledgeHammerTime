use std::collections::BTreeMap;
use std::time::Duration;

use laravel::cache;
use laravel::db;
use laravel::http::client::{self, PendingRequest};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Crowdin;
use crate::models::{
    CrowdinUser, TranslationCreditOverride, TranslationCreditOverrideProposal, TranslationProgress, Translator, User,
};
use crate::support::{avatars, locales};

const REMOVED_USER: &str = "REMOVED_USER";

/// Languages the project translates itself, where a suggestion nobody approved does not earn a credit
const OWN_LANGUAGES: [&str; 2] = ["en-GB", "hu"];

fn earns_credit(translator: &Translator) -> bool {
    translator.approved > 0 || !OWN_LANGUAGES.contains(&translator.language_code.as_str())
}

fn cache_key(code: &str) -> String {
    format!("crowdin-credits-locale-{code}-v1")
}

/// Who translated a language and how far along it is, for the sidebar credits and the language progress bars
pub async fn locale_data(route: &str) -> laravel::Result<Value> {
    let code = locales::crowdin_code(route).to_owned();

    cache::remember(&cache_key(&code), 1.hour(), async || build_locale_data(&code).await).await
}

async fn build_locale_data(code: &str) -> laravel::Result<Value> {
    let project_id = laravel::config().section::<Crowdin>().project_id.unwrap_or_default();

    let translators = Translator::query()
        .filter(
            Translator::language_code.eq(code)
                & Translator::hide.eq(false)
                & (Translator::translated.gt(0) | Translator::voted.gt(0)),
        )
        .get()
        .await?
        .into_iter()
        .filter(earns_credit)
        .collect::<Vec<_>>();

    // A person who contributed to several projects counts once, preferring the main project
    let mut by_user: BTreeMap<i64, &Translator> = BTreeMap::new();
    for translator in &translators {
        let keep = by_user
            .get(&translator.crowdin_user_id)
            .is_none_or(|_| translator.project_id == project_id);
        if keep {
            by_user.insert(translator.crowdin_user_id, translator);
        }
    }

    let ids: Vec<i64> = by_user.keys().copied().collect();
    let users = CrowdinUser::query().filter(CrowdinUser::id.is_in(&ids)).get().await?;

    let overrides = TranslationCreditOverride::query()
        .filter(
            TranslationCreditOverride::language_code.eq(code) & TranslationCreditOverride::crowdin_user_id.is_in(&ids),
        )
        .get()
        .await?;

    let mut credits: Vec<Value> = Vec::new();
    for user in users.iter().filter(|user| user.username != REMOVED_USER) {
        let credit = overrides.iter().find(|row| row.crowdin_user_id == user.id);
        if credit.is_some_and(|row| row.hide) {
            continue;
        }

        let avatar_url = match credit.and_then(|row| row.avatar_url.as_deref()) {
            Some(uri) => avatars::resolve_uri(uri).await?,
            None => user.avatar_url.clone(),
        };

        credits.push(json!({
            "displayName": credit
                .and_then(|row| row.display_name.as_deref())
                .or(user.full_name.as_deref())
                .unwrap_or(&user.username),
            "url": credit.and_then(|row| row.url.clone()).unwrap_or_else(|| user.profile_url()),
            "avatarUrl": avatar_url,
        }));
    }

    let progress = TranslationProgress::first_where(
        TranslationProgress::project_id.eq(project_id) & TranslationProgress::language_code.eq(code),
    )
    .await?
    .map(|progress| json!({ "translation": progress.translation, "approval": progress.approval }));

    Ok(json!({ "credits": credits, "progress": progress }))
}

fn crowdin(config: &Crowdin) -> PendingRequest {
    client::base_url(&config.base_url)
        .token(config.api_key.as_deref().unwrap_or_default())
        .accept_json()
        .ensure_successful()
}

/// The Crowdin accounts of a person with what each contributed per language and the credit they chose for it
pub async fn profile_accounts(user: &User) -> laravel::Result<Vec<Value>> {
    let project_id = laravel::config().section::<Crowdin>().project_id.unwrap_or_default();
    let mut accounts = Vec::new();

    for account in user
        .crowdin_users()
        .order_by(CrowdinUser::username.asc())
        .order_by(CrowdinUser::id.asc())
        .get()
        .await?
    {
        let translators = Translator::query()
            .filter(Translator::crowdin_user_id.eq(account.id))
            .get()
            .await?;
        let overrides = TranslationCreditOverride::query()
            .filter(TranslationCreditOverride::crowdin_user_id.eq(account.id))
            .get()
            .await?;
        let proposals = TranslationCreditOverrideProposal::query()
            .filter(TranslationCreditOverrideProposal::crowdin_user_id.eq(account.id))
            .get()
            .await?;

        // One entry per language, preferring the main project's numbers
        let mut by_language: BTreeMap<&str, &Translator> = BTreeMap::new();
        for translator in &translators {
            let keep = by_language
                .get(translator.language_code.as_str())
                .is_none_or(|_| translator.project_id == project_id);
            if keep {
                by_language.insert(&translator.language_code, translator);
            }
        }

        let mut entries = Vec::new();
        for (code, translator) in by_language {
            let credit = match overrides.iter().find(|row| row.language_code == code) {
                Some(row) => Some(override_info(row).await?),
                None => None,
            };
            let proposal = proposals
                .iter()
                .find(|row| row.language_code == code)
                .map(proposal_info);

            entries.push(json!({
                "id": translator.id.to_string(),
                "languageCode": code,
                "translated": translator.translated,
                "approved": translator.approved,
                "voted": translator.voted,
                "override": credit,
                "proposal": proposal,
            }));
        }

        let mut info = account.for_display();
        if laravel::now().timestamp().as_second() - account.updated_at.as_second() > 3600 {
            info["staleAt"] = json!(laravel::now().timestamp().to_string());
            crate::jobs::refresh_user_info::RefreshCrowdinUserInfo {
                crowdin_user_id: account.id,
            }
            .dispatch()
            .await?;
        }
        info["translators"] = Value::Array(entries);
        accounts.push(info);
    }

    Ok(accounts)
}

fn avatar_parts(uri: &Option<String>) -> (Option<&str>, Option<&str>) {
    uri.as_deref()
        .and_then(avatars::parse_uri)
        .map_or((None, None), |(provider, id)| (Some(provider), Some(id)))
}

async fn override_info(row: &TranslationCreditOverride) -> laravel::Result<Value> {
    let (provider, id) = avatar_parts(&row.avatar_url);
    let avatar_url = match &row.avatar_url {
        Some(uri) => avatars::resolve_uri(uri).await?,
        None => None,
    };

    Ok(json!({
        "displayName": row.display_name,
        "avatarProvider": provider,
        "avatarId": id,
        "avatarUrl": avatar_url,
        "url": row.url,
        "hide": row.hide,
    }))
}

fn proposal_info(row: &TranslationCreditOverrideProposal) -> Value {
    let (provider, id) = avatar_parts(&row.avatar_url);

    json!({
        "displayName": row.display_name,
        "avatarProvider": provider,
        "avatarId": id,
        "url": row.url,
        "rejectedAt": row.rejected_at.map(|at| at.to_string()),
    })
}

const INDEXED_CACHE_KEY: &str = "crowdin-credits-data-v1";

/// Every contributor once, and for each language who contributed to it, how far along it is and the approved overrides
pub async fn indexed_report_data() -> laravel::Result<Value> {
    cache::remember(INDEXED_CACHE_KEY, 1.hour(), build_indexed_report_data).await
}

async fn build_indexed_report_data() -> laravel::Result<Value> {
    let project_id = laravel::config().section::<Crowdin>().project_id.unwrap_or_default();
    let translators = Translator::query()
        .filter(Translator::hide.eq(false) & (Translator::translated.gt(0) | Translator::voted.gt(0)))
        .get()
        .await?
        .into_iter()
        .filter(earns_credit)
        .collect::<Vec<_>>();
    let user_ids: Vec<i64> = translators
        .iter()
        .map(|translator| translator.crowdin_user_id)
        .collect();
    let users = CrowdinUser::query()
        .filter(CrowdinUser::id.is_in(&user_ids))
        .get()
        .await?;

    let mut data = json!({ "users": {}, "languages": {} });
    for user in &users {
        data["users"][user.id.to_string()] = if user.username == REMOVED_USER {
            Value::Null
        } else {
            let mut info = json!({ "username": user.username, "avatarUrl": user.avatar_url });
            if let Some(name) = user.full_name.as_deref().filter(|name| !name.is_empty()) {
                info["fullName"] = json!(name);
            }
            info
        };
    }

    for translator in translators
        .iter()
        .filter(|translator| users.iter().any(|user| user.id == translator.crowdin_user_id))
    {
        let ids = &mut data["languages"][&translator.language_code]["translatorIds"];
        if ids.is_null() {
            *ids = json!([]);
        }
        let id = json!(translator.crowdin_user_id.to_string());
        if !ids.as_array().is_some_and(|ids| ids.contains(&id)) {
            ids.as_array_mut().expect("a list").push(id);
        }
    }

    for progress in TranslationProgress::query()
        .filter(TranslationProgress::project_id.eq(project_id))
        .get()
        .await?
    {
        let language = &mut data["languages"][&progress.language_code];
        if language["translatorIds"].is_null() {
            language["translatorIds"] = json!([]);
        }
        language["progress"] = json!({ "approval": progress.approval, "translation": progress.translation });
    }

    for row in TranslationCreditOverride::query()
        .filter(TranslationCreditOverride::approved_by.is_not_null())
        .get()
        .await?
    {
        let language = &mut data["languages"][&row.language_code];
        if language["translatorIds"].is_null() {
            language["translatorIds"] = json!([]);
        }
        if language["overrides"].is_null() {
            language["overrides"] = json!({});
        }
        language["overrides"][row.crowdin_user_id.to_string()] = if row.hide {
            Value::Null
        } else {
            override_info(&row).await?
        };
    }

    Ok(data)
}

/// Drops every language's cached credits, after something that changes them
pub async fn invalidate_cache() -> laravel::Result<()> {
    cache::forget(INDEXED_CACHE_KEY).await?;

    for (_, route) in locales::routes() {
        cache::forget(&cache_key(locales::crowdin_code(route))).await?;
    }

    Ok(())
}

pub struct ImportResult {
    pub translators: usize,
    pub languages: usize,
}

/// Replaces the stored translators and language progress with what Crowdin reports now
pub async fn import(config: &Crowdin) -> laravel::Result<ImportResult> {
    let project_id = config
        .project_id
        .ok_or_else(|| laravel::Error::msg("CROWDIN_PROJECT_ID is not set"))?;
    let api = crowdin(config);

    let report = top_members_report(&api, project_id).await?;
    let translators = persist_translators(&report, project_id, config.developer_id).await?;

    let languages = persist_progress(&api, project_id).await?;

    invalidate_cache().await?;

    Ok(ImportResult { translators, languages })
}

async fn top_members_report(api: &PendingRequest, project_id: i64) -> laravel::Result<Value> {
    let path = format!("/projects/{project_id}/reports");
    let created: Value = api
        .post(&path)
        .json(json!({
            "name": "top-members",
            "schema": {
                "unit": "strings",
                "format": "json",
                "dateFrom": "1970-01-01T00:00:00+00:00",
                "dateTo": laravel::now().strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string(),
            },
        }))
        .await?
        .json()?;
    let report_id = created["data"]["identifier"].as_str().unwrap_or_default().to_owned();

    // The report takes a while to generate, so wait for it with a growing pause
    let mut pause = Duration::from_millis(100);
    loop {
        tokio::time::sleep(pause).await;
        pause = (pause * 2).min(Duration::from_secs(10));

        let status: Value = api.get(format!("{path}/{report_id}")).await?.json()?;
        if status["data"]["status"] == "finished" || status["data"]["progress"].as_i64() >= Some(100) {
            break;
        }
    }

    let link: Value = api.get(format!("{path}/{report_id}/download")).await?.json()?;
    let url = link["data"]["url"].as_str().unwrap_or_default();

    Ok(client::get(url).ensure_successful().await?.json()?)
}

pub async fn persist_translators(report: &Value, project_id: i64, developer_id: Option<i64>) -> laravel::Result<usize> {
    let mut kept = Vec::new();
    let hidden: std::collections::HashSet<(i64, String)> = Translator::query()
        .filter(Translator::hide.eq(true))
        .get()
        .await?
        .into_iter()
        .map(|row| (row.crowdin_user_id, row.language_code))
        .collect();

    for entry in report["data"].as_array().into_iter().flatten() {
        let user = &entry["user"];
        let Some(id) = user["id"]
            .as_i64()
            .or_else(|| user["id"].as_str().and_then(|id| id.parse().ok()))
        else {
            continue;
        };
        if Some(id) == developer_id {
            continue;
        }

        let username = user["username"].as_str().unwrap_or_default();
        let full_name = user["fullName"]
            .as_str()
            .map(|name| name.strip_suffix(&format!(" ({username})")).unwrap_or(name))
            .filter(|name| *name != username);

        CrowdinUser::update_or_create(
            CrowdinUser::id.eq(id),
            create!(CrowdinUser {
                username,
                full_name,
                avatar_url: user["avatarUrl"].as_str(),
                ..
            }),
        )
        .await?;

        for language in entry["languages"].as_array().into_iter().flatten() {
            let Some(code) = language["id"].as_str() else { continue };
            let translator = Translator::update_or_create(
                Translator::project_id.eq(project_id)
                    & Translator::crowdin_user_id.eq(id)
                    & Translator::language_code.eq(code),
                create!(Translator {
                    translated: entry["translated"].as_i64().unwrap_or_default() as i32,
                    approved: entry["approved"].as_i64().unwrap_or_default() as i32,
                    voted: entry["voted"].as_i64().unwrap_or_default() as i32,
                    hide: hidden.contains(&(id, code.to_owned())),
                    ..
                }),
            )
            .await?;
            kept.push(translator.id);
        }
    }

    Translator::query()
        .filter(Translator::project_id.eq(project_id) & Translator::hide.eq(false) & Translator::id.is_not_in(&kept))
        .delete()
        .await?;

    Ok(kept.len())
}

/// Stores whether a translator wants to be credited for a language
pub async fn set_credit_hidden(crowdin_user_id: i64, language_code: &str, hide: bool) -> laravel::Result<()> {
    let rows = Translator::query()
        .filter(Translator::crowdin_user_id.eq(crowdin_user_id) & Translator::language_code.eq(language_code))
        .get()
        .await?;

    if rows.is_empty() && hide {
        let project_id = laravel::config().section::<Crowdin>().project_id.unwrap_or_default();
        create!(Translator {
            project_id,
            crowdin_user_id,
            language_code,
            translated: 0,
            approved: 0,
            voted: 0,
            hide: true,
        })
        .await?;
    }
    for mut row in rows {
        update!(row { hide }).await?;
    }

    Ok(())
}

/// Credits hidden from an account that has since been deleted get their setting back when the Crowdin account is linked again, so
/// they can be unhidden
pub async fn restore_hide_overrides(crowdin_user_id: i64, user_id: laravel::str::Uuid) -> laravel::Result<()> {
    let hidden = Translator::query()
        .filter(Translator::crowdin_user_id.eq(crowdin_user_id) & Translator::hide.eq(true))
        .get()
        .await?;

    for translator in hidden {
        let language_code = translator.language_code.as_str();
        let exists = TranslationCreditOverride::first_where(
            TranslationCreditOverride::crowdin_user_id.eq(crowdin_user_id)
                & TranslationCreditOverride::language_code.eq(language_code),
        )
        .await?
        .is_some();
        if !exists {
            create!(TranslationCreditOverride {
                crowdin_user_id,
                language_code,
                created_by: user_id,
                hide: true,
                ..
            })
            .await?;
        }
    }

    Ok(())
}

async fn persist_progress(api: &PendingRequest, project_id: i64) -> laravel::Result<usize> {
    const LIMIT: usize = 500;
    let mut offset = 0;
    let mut stored = 0;

    loop {
        let page: Value = api
            .get(format!("/projects/{project_id}/languages/progress"))
            .query([("limit", LIMIT), ("offset", offset)])
            .await?
            .json()?;
        let items = page["data"].as_array().cloned().unwrap_or_default();

        for item in &items {
            let data = &item["data"];
            let Some(code) = data["languageId"].as_str() else {
                continue;
            };

            TranslationProgress::update_or_create(
                TranslationProgress::project_id.eq(project_id) & TranslationProgress::language_code.eq(code),
                create!(TranslationProgress {
                    translation: data["translationProgress"].as_i64().unwrap_or_default() as i16,
                    approval: data["approvalProgress"].as_i64().unwrap_or_default() as i16,
                    ..
                }),
            )
            .await?;
            stored += 1;
        }

        offset += LIMIT;
        if items.len() < LIMIT {
            return Ok(stored);
        }
    }
}

/// Asks Crowdin who a project member is and stores the answer, which also marks the row as freshly checked
pub async fn refresh_user_info(id: i64) -> laravel::Result<CrowdinUser> {
    let config = laravel::config();
    let crowdin_config = config.section::<Crowdin>();
    let project_id = crowdin_config
        .project_id
        .ok_or_else(|| laravel::Error::msg("CROWDIN_PROJECT_ID is not set"))?;
    let response: Value = crowdin(crowdin_config)
        .get(format!("/projects/{project_id}/members/{id}"))
        .await?
        .json()?;
    let member = &response["data"];
    let username = member["username"].as_str().unwrap_or_default();

    let account = CrowdinUser::update_or_create(
        CrowdinUser::id.eq(id),
        create!(CrowdinUser {
            username,
            full_name: member["fullName"].as_str(),
            avatar_url: member["avatarUrl"].as_str(),
            ..
        }),
    )
    .await?;
    laravel::db::query!("UPDATE crowdin_users SET updated_at = now() WHERE id = {id}")
        .update()
        .await?;

    Ok(account)
}

/// Forgets the tokens stored for a Crowdin account that is being unlinked (nothing is revoked with Crowdin)
pub async fn clear_stored_tokens(crowdin_user_id: i64) {
    let _ = db::query!(
        "UPDATE crowdin_users SET access_token = NULL, refresh_token = NULL, scopes = NULL, token_expires = NULL WHERE id = {crowdin_user_id}"
    )
    .statement()
    .await;
}
