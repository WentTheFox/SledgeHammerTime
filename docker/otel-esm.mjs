// Loaded with `node --import` before otel.cjs. The SSR bundle imports `http` as an ES module, which the `require` hook the
// instrumentation relies on never sees (the http server then goes untraced), so the loader hook has to cover those imports.
// Like otel.cjs it does nothing unless tracing is configured.
import { register } from 'node:module';

const enabled =
    (process.env.OTEL_EXPORTER_OTLP_ENDPOINT || process.env.OTEL_EXPORTER_OTLP_TRACES_ENDPOINT) &&
    process.env.OTEL_SDK_DISABLED !== 'true';

if (enabled) {
    register('@opentelemetry/instrumentation/hook.mjs', import.meta.url);
}
