use crate::config::services::Crowdin;
use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "translators" add column "hide" boolean not null default '0'"#).statement().await?;

    db::query!(
        tx,
        "UPDATE translators t SET hide = true
         FROM translation_credit_overrides o
         WHERE o.hide AND o.crowdin_user_id = t.crowdin_user_id AND o.language_code = t.language_code"
    )
    .update()
    .await?;

    // The import used to skip hidden translators and clean up their rows
    let project_id = laravel::config().section::<Crowdin>().project_id.unwrap_or_default();
    db::query!(
        tx,
        "INSERT INTO translators (id, project_id, crowdin_user_id, language_code, hide, created_at, updated_at)
         SELECT gen_random_uuid(), {project_id}, o.crowdin_user_id, o.language_code, true, now(), now()
         FROM translation_credit_overrides o
         WHERE o.hide AND NOT EXISTS (
             SELECT 1 FROM translators t WHERE t.crowdin_user_id = o.crowdin_user_id AND t.language_code = o.language_code
         )"
    )
    .insert()
    .await?;

    Ok(())
}
