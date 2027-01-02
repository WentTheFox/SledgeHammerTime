use laravel::config::queue::{DatabaseFailedJobs, FailedJobs, Queue};
use laravel::config::{self, Env};

#[config::section]
fn queue(env: &Env) -> Queue {
    let mut queue = Queue::from_env(env);

    // `failed_jobs` belongs to the PHP app, which shares this database and has other columns in it
    queue.failed = FailedJobs::Database(DatabaseFailedJobs::new().table("rust_failed_jobs"));

    queue
}
