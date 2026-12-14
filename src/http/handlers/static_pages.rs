use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

use crate::support::locales;

pub async fn legal(request: Request) -> Page {
    let locale = locales::for_request(&request);

    inertia::render(
        "Legal/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "actions", "botInfo", "legal"]) },
    )
}

pub async fn add_bot(request: Request) -> Page {
    let locale = locales::for_request(&request);

    inertia::render(
        "AddApp/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "actions", "botInfo", "addApp", "timestampPicker"]) },
    )
}

/// The gallery of the design system's elements, as the frontend shows them
pub async fn design(request: Request) -> Page {
    let locale = locales::for_request(&request);

    inertia::render(
        "Design/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "actions", "design", "botInfo", "timestampPicker"]) },
    )
}
