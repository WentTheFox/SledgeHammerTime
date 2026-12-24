use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translations;

use crate::models::FaqEntry;
pub async fn show() -> laravel::Result<Page> {
    let faq_entries = FaqEntry::query().order_by(FaqEntry::identifier.asc()).get().await?;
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
            translations => translations(&["actions", "botInfo", "global", "timestampPicker"]),
        },
    ))
}
