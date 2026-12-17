use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "settings" ("id" uuid not null default gen_random_uuid(), "setting" varchar(64) not null, "value" json not null, "discord_user_id" bigint not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "settings" add constraint "settings_discord_user_id_foreign" foreign key ("discord_user_id") references "discord_users" ("id") on delete no action on update no action"#).statement().await?;
    tx.query(r#"alter table "settings" add constraint "settings_setting_discord_user_id_unique" unique ("setting", "discord_user_id")"#).statement().await?;
    tx.query(r#"alter table "settings" add primary key ("id")"#).statement().await?;

    Ok(())
}
