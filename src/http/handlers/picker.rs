use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

use crate::models::FaqEntry;
use crate::support::locales;

pub async fn show(request: Request) -> laravel::Result<Page> {
    let i18n = translator();
    let faq_entries = FaqEntry::query().order_by(FaqEntry::identifier.asc()).get().await?;
    let locale = locales::for_request(&request);
    let current_time = laravel::now();
    let now = current_time
        .with()
        .second(0)
        .subsec_nanosecond(0)
        .build()
        .unwrap_or(current_time);

    Ok(inertia::render(
        "Picker",
        props! {
            initialUtcDate => now.format("%Y-%m-%d"),
            initialUtcTime => now.format("%H:%M:%S"),
            initialTimestamp => now.timestamp().as_second(),
            faqEntries => faq_entries.iter().map(FaqEntry::for_display).collect::<Vec<_>>(),
            translations => i18n.namespaces(locale, &["actions", "botInfo", "global", "timestampPicker"]),
        },
    ))
}
