use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::support::lang;

pub async fn show(request: Request) -> Page {
    let locale = lang::resolve_locale(request.header("accept-language"));

    inertia::render(
        "Localization",
        props! { translations => lang::namespaces(locale, &["global", "timestampPicker", "profile"]) },
    )
}
