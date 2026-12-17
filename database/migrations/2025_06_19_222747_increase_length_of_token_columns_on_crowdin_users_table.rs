use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(r#"alter table "crowdin_users" alter column "access_token" type varchar(1200), alter column "access_token" drop not null, alter column "access_token" drop default, alter column "access_token" drop identity if exists"#).statement().await?;
    tx.query(r#"alter table "crowdin_users" alter column "refresh_token" type varchar(1000), alter column "refresh_token" drop not null, alter column "refresh_token" drop default, alter column "refresh_token" drop identity if exists"#).statement().await?;
    tx.query(r#"comment on column "crowdin_users"."access_token" is NULL"#).statement().await?;
    tx.query(r#"comment on column "crowdin_users"."refresh_token" is NULL"#).statement().await?;

    Ok(())
}
