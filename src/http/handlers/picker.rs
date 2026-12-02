use chrono::{Timelike, Utc};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

pub async fn show(request: Request) -> Page {
    let i18n = translator();
    let locale = i18n.resolve_locale(request.header("accept-language"));
    let now = Utc::now()
        .with_second(0)
        .and_then(|time| time.with_nanosecond(0))
        .unwrap_or_else(Utc::now);

    inertia::render(
        "Picker",
        props! {
            initialUtcDate => now.format("%Y-%m-%d").to_string(),
            initialUtcTime => now.format("%H:%M:%S").to_string(),
            initialTimestamp => now.timestamp(),
            translations => i18n.namespaces(locale, &["actions", "global", "timestampPicker"]),
        },
    )
}
