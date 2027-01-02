use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "personal_access_tokens" add column "discord_user_id" bigint null"#).statement().await?;
    tx.query(r#"alter table "personal_access_tokens" add constraint "personal_access_tokens_discord_user_id_foreign" foreign key ("discord_user_id") references "discord_users" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"create index "personal_access_tokens_discord_user_id_index" on "personal_access_tokens" ("discord_user_id")"#).statement().await?;

    Ok(())
}
