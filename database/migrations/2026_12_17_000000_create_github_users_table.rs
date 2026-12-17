use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"create table "github_users" ("id" bigint not null, "login" varchar(255) not null, "name" varchar(255) null, "user_id" uuid not null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#).statement().await?;
    tx.query(r#"alter table "github_users" add constraint "github_users_user_id_foreign" foreign key ("user_id") references "users" ("id") on delete cascade"#).statement().await?;
    tx.query(r#"alter table "github_users" add primary key ("id")"#).statement().await?;

    Ok(())
}
