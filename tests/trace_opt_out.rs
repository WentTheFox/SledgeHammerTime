use app::support::trace_opt_out;
use laravel::testing::prelude::*;
use opentelemetry_sdk::trace::{InMemorySpanExporter, Sampler, SimpleSpanProcessor};

// One test: the logger that carries the tracing layer can only be installed once in a process
#[tokio::test]
async fn nothing_is_recorded_for_a_visitor_who_opted_out() {
    let exporter = InMemorySpanExporter::default();
    let processor = SimpleSpanProcessor::new(exporter.clone());
    let app = app::testing::configure()
        .with_env("OTEL_SDK_DISABLED", "false")
        .with_logging(move |logging, _| {
            logging.tracer_provider(trace_opt_out::provider(processor, Sampler::AlwaysOn).build());
        })
        .create();
    let _logs = app.init_logging().expect("the logger installs");

    // The first request also sets up the database, which is traced
    app.get("/en").await.assert_ok();
    exporter.reset();

    app.get("/en").await.assert_ok();
    let spans = exporter.get_finished_spans().expect("the spans");
    let request = spans
        .iter()
        .find(|span| span.attributes.iter().any(|a| a.key.as_str() == "url.path"))
        .expect("the request's span is recorded");
    assert!(
        spans
            .iter()
            .any(|span| span.parent_span_id == request.span_context.span_id()),
        "the picker queries the database, so the request has child spans"
    );
    exporter.reset();

    app.get("/en")
        .header("cookie", "ht_trace_optout=1893456000000")
        .await
        .assert_ok();
    let spans = exporter.get_finished_spans().expect("the spans");
    assert!(spans.is_empty(), "recorded for an opted-out visitor: {spans:#?}");

    app.get("/en").header("cookie", "ht_trace_optout=").await.assert_ok();
    assert!(!exporter.get_finished_spans().expect("the spans").is_empty());
}
