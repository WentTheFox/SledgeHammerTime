use laravel::testing::prelude::*;

// Kept apart from tests/trace_id.rs: the tracing that test installs belongs to its whole process
#[laravel::test]
async fn without_tracing_there_is_no_trace_id(app: Application) {
    assert!(app.get("/en/legal").await.header("x-trace-id").is_none());
}
