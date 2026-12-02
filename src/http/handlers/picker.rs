use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

use crate::support::locales;

pub async fn show(request: Request) -> Page {
    let i18n = translator();
    let locale = locales::for_request(&request);
    let current_time = laravel::now();
    let now = current_time
        .with()
        .second(0)
        .subsec_nanosecond(0)
        .build()
        .unwrap_or(current_time);

    inertia::render(
        "Picker",
        props! {
            initialUtcDate => now.format("%Y-%m-%d"),
            initialUtcTime => now.format("%H:%M:%S"),
            initialTimestamp => now.timestamp().as_second(),
            translations => i18n.namespaces(locale, &["actions", "global", "timestampPicker"]),
        },
    )
}
