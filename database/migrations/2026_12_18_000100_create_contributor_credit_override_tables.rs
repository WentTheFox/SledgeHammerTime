use laravel::db::Transaction;

// Keyed by GitHub user ID without a foreign key: unlinking the GitHub account deletes its row, and must not bring back
// someone who hid themselves
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for statement in [
        r#"create table "contributor_credit_overrides" ("id" uuid not null, "github_id" bigint not null, "created_by" uuid null references "users" ("id") on delete set null, "approved_by" uuid null references "users" ("id") on delete set null, "approved_at" timestamp(0) with time zone null, "display_name" varchar(255) null, "avatar_url" varchar(255) null, "url" varchar(255) null, "hide" boolean not null default false, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#,
        r#"alter table "contributor_credit_overrides" add primary key ("id")"#,
        r#"alter table "contributor_credit_overrides" add constraint "contributor_credit_overrides_github_id_unique" unique ("github_id")"#,
        r#"create table "contributor_credit_override_proposals" ("id" uuid not null, "github_id" bigint not null, "proposed_by" uuid not null references "users" ("id") on delete cascade, "rejected_by" uuid null references "users" ("id") on delete set null, "rejected_at" timestamp(0) with time zone null, "display_name" varchar(255) null, "avatar_url" varchar(255) null, "url" varchar(255) null, "created_at" timestamp(0) with time zone null, "updated_at" timestamp(0) with time zone null)"#,
        r#"alter table "contributor_credit_override_proposals" add primary key ("id")"#,
        r#"alter table "contributor_credit_override_proposals" add constraint "contributor_credit_override_proposals_github_id_unique" unique ("github_id")"#,
    ] {
        tx.query(statement).statement().await?;
    }

    Ok(())
}
