use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "crowdin_users" ("id" bigint not null, "username" varchar(255) not null, "full_name" varchar(255) null, "avatar_url" varchar(255) null, "access_token" varchar(128) null, "refresh_token" varchar(128) null, "scopes" varchar(128) null, "token_expires" timestamp(0) with time zone null, "user_id" uuid not null, "display_name" varchar(255) null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "crowdin_users" add constraint "crowdin_users_user_id_foreign" foreign key ("user_id") references "users" ("id") on delete cascade on update cascade"#).statement().await?;
    tx.query(r#"alter table "crowdin_users" add primary key ("id")"#).statement().await?;

    Ok(())
}
