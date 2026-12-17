use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "discord_users" ("id" bigint not null, "name" varchar(32) not null, "discriminator" char(4) not null, "avatar" varchar(64) null, "access_token" varchar(128) null, "refresh_token" varchar(128) null, "scopes" varchar(128) null, "token_expires" timestamp(0) with time zone null, "user_id" uuid null, "display_name" varchar(255) null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "discord_users" add primary key ("id")"#).statement().await?;

    Ok(())
}
