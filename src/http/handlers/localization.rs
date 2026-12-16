use laravel::inertia::{self, Page, props};
use laravel_rust_i18n::laravel::namespaces;

pub async fn show() -> Page {
    inertia::render(
        "Localization",
        props! { translations => namespaces(&["global", "actions", "botInfo", "timestampPicker", "profile"]) },
    )
}
