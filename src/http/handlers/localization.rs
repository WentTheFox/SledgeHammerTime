use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

pub async fn show(request: Request) -> Page {
    let i18n = translator();
    let locale = i18n.resolve_locale(request.header("accept-language"));

    inertia::render(
        "Localization",
        props! { translations => i18n.namespaces(locale, &["global", "actions", "botInfo", "timestampPicker", "profile"]) },
    )
}
