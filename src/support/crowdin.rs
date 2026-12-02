use std::collections::BTreeMap;
use std::time::Duration;

use laravel::cache;
use laravel::http::client::{self, PendingRequest};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Crowdin;
use crate::models::{CrowdinUser, TranslationProgress, Translator};
use crate::support::locales;

const REMOVED_USER: &str = "REMOVED_USER";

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
        .filter(Translator::language_code.eq(code) & (Translator::translated.gt(0) | Translator::voted.gt(0)))
        .get()
        .await?;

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

    let credits: Vec<Value> = users
        .iter()
        .filter(|user| user.username != REMOVED_USER)
        .map(|user| {
            json!({
                "displayName": user.full_name.as_deref().unwrap_or(&user.username),
                "url": user.profile_url(),
                "avatarUrl": user.avatar_url,
            })
        })
        .collect();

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

    for (_, route) in locales::routes() {
        cache::forget(&cache_key(locales::crowdin_code(route))).await?;
    }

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
                "dateTo": laravel::now().to_string(),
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

async fn persist_translators(report: &Value, project_id: i64, developer_id: Option<i64>) -> laravel::Result<usize> {
    let mut kept = Vec::new();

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
                    ..
                }),
            )
            .await?;
            kept.push(translator.id);
        }
    }

    Translator::query()
        .filter(Translator::project_id.eq(project_id) & Translator::id.is_not_in(&kept))
        .delete()
        .await?;

    Ok(kept.len())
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
                    translation: data["translationProgress"].as_i64().unwrap_or_default() as i32,
                    approval: data["approvalProgress"].as_i64().unwrap_or_default() as i32,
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
