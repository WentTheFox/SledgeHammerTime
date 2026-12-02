use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use laravel_rust_i18n::laravel::translator;

use crate::support::locales;

pub async fn legal(request: Request) -> Page {
    let locale = locales::for_request(&request);

    inertia::render(
        "Legal/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "legal"]) },
    )
}

pub async fn add_bot(request: Request) -> Page {
    let locale = locales::for_request(&request);

    inertia::render(
        "AddApp/IndexComponent",
        props! { translations => translator().namespaces(locale, &["global", "addApp", "timestampPicker"]) },
    )
}
