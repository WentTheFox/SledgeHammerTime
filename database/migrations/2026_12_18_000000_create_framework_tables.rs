use laravel::db::Transaction;

/// The tables the framework's database drivers use, next to the ones shared with the PHP app. Nothing here touches those: the PHP
/// app has a `failed_jobs` table of its own with other columns, so ours has another name (see `config/queue.rs`).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for sql in [
        "CREATE TABLE sessions (
            id varchar(255) PRIMARY KEY,
            user_id uuid,
            ip_address varchar(45),
            user_agent text,
            payload text NOT NULL,
            last_activity timestamptz NOT NULL
        )",
        "CREATE INDEX sessions_user_id_index ON sessions (user_id)",
        "CREATE INDEX sessions_last_activity_index ON sessions (last_activity)",
        "CREATE TABLE cache (
            key varchar(255) PRIMARY KEY,
            value text NOT NULL,
            expiration timestamptz NOT NULL
        )",
        "CREATE INDEX cache_expiration_index ON cache (expiration)",
        "CREATE TABLE cache_locks (
            key varchar(255) PRIMARY KEY,
            owner varchar(255) NOT NULL,
            expiration timestamptz NOT NULL
        )",
        "CREATE INDEX cache_locks_expiration_index ON cache_locks (expiration)",
        "CREATE TABLE jobs (
            id bigserial PRIMARY KEY,
            queue varchar(255) NOT NULL,
            payload text NOT NULL,
            attempts integer NOT NULL DEFAULT 0,
            reserved_at timestamptz,
            available_at timestamptz NOT NULL,
            created_at timestamptz NOT NULL
        )",
        "CREATE INDEX jobs_queue_id_index ON jobs (queue, id)",
        "CREATE TABLE rust_failed_jobs (
            id bigserial PRIMARY KEY,
            job_id varchar(36) NOT NULL UNIQUE,
            connection varchar(255) NOT NULL,
            queue varchar(255) NOT NULL,
            payload text NOT NULL,
            error text NOT NULL,
            failed_at timestamptz NOT NULL
        )",
        "CREATE INDEX rust_failed_jobs_connection_queue_failed_at_index ON rust_failed_jobs (connection, queue, failed_at)",
        "CREATE TABLE job_batches (
            id varchar(36) PRIMARY KEY,
            name varchar(255),
            total_jobs integer NOT NULL,
            pending_jobs integer NOT NULL,
            failed_jobs integer NOT NULL,
            options text NOT NULL,
            created_at timestamptz NOT NULL,
            cancelled_at timestamptz,
            finished_at timestamptz
        )",
        "CREATE TABLE job_batch_jobs (
            batch_id varchar(36) NOT NULL,
            job_id varchar(36) NOT NULL,
            status varchar(16) NOT NULL,
            PRIMARY KEY (batch_id, job_id)
        )",
    ] {
        tx.query(sql).statement().await?;
    }

    Ok(())
}
