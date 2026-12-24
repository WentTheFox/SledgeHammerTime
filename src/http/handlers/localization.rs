use laravel::inertia::{self, Page, props};
use laravel_rust_i18n::laravel::translations;

pub async fn show() -> Page {
    inertia::render(
        "Localization",
        props! { translations => translations(&["global", "actions", "botInfo", "timestampPicker", "profile"]) },
    )
}
