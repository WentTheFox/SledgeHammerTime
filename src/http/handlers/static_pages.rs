use laravel::inertia::{self, Page, props};

use laravel_rust_i18n::laravel::translations;

pub async fn legal() -> Page {
    inertia::render(
        "Legal/IndexComponent",
        props! { translations => translations(&["global", "actions", "botInfo", "legal"]) },
    )
}

pub async fn add_bot() -> Page {
    inertia::render(
        "AddApp/IndexComponent",
        props! { translations => translations(&["global", "actions", "botInfo", "addApp", "timestampPicker"]) },
    )
}

/// The gallery of the design system's elements, as the frontend shows them
pub async fn design() -> Page {
    inertia::render(
        "Design/IndexComponent",
        props! { translations => translations(&["global", "actions", "design", "botInfo", "timestampPicker"]) },
    )
}
