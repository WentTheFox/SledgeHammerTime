use laravel::testing::prelude::*;
use opentelemetry_sdk::trace::SdkTracerProvider;

fn traced() -> Application {
    app::testing::configure()
        .with_env("OTEL_SDK_DISABLED", "false")
        .with_logging(|logging, _| {
            logging.tracer_provider(SdkTracerProvider::builder().build());
        })
        .create()
}

// The tracing layer is only installed for an application that sets its logging up, which the test macro does not do
#[tokio::test]
async fn a_traced_request_tells_the_page_its_trace() {
    let app = traced();
    let _logs = app.init_logging().expect("the logger installs");
    let response = app.get("/en/legal").await;
    let trace_id = response.header("x-trace-id").expect("a trace id").to_owned();

    assert_eq!(trace_id.len(), 32);
    assert!(trace_id.chars().all(|c| c.is_ascii_hexdigit()));
}

#[laravel::test(app = traced)]
async fn a_visitor_who_opted_out_gets_no_trace_id(app: Application) {
    let response = app
        .get("/en/legal")
        .header("cookie", "ht_trace_optout=1893456000000")
        .await;

    assert!(response.header("x-trace-id").is_none());
}
