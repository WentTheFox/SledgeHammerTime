use laravel::prelude::*;
use laravel_rust_i18n::laravel::{LocaleRouting, locale, locale_routing, translator, url_locale};

/// The language segment of a URL and the catalog locale it shows, e.g. `/zh` shows `zh_CN`
pub static ROUTES: [(&str, &str); 42] = [
    ("ar", "ar"),
    ("bg", "bg"),
    ("ca", "ca"),
    ("cs", "cs"),
    ("cy", "cy"),
    ("da", "da"),
    ("de", "de"),
    ("el", "el"),
    ("en-GB", "en_GB"),
    ("en", "en"),
    ("es", "es"),
    ("eo", "eo"),
    ("fa", "fa"),
    ("fi", "fi"),
    ("fr", "fr"),
    ("he", "he"),
    ("hi", "hi"),
    ("hr", "hr"),
    ("hu", "hu"),
    ("id", "id"),
    ("it", "it"),
    ("ja", "ja"),
    ("ko", "ko"),
    ("lt", "lt"),
    ("lv", "lv"),
    ("ms", "ms"),
    ("nl", "nl"),
    ("nb", "nb"),
    ("pl", "pl"),
    ("pt", "pt"),
    ("pt-BR", "pt_BR"),
    ("ro", "ro"),
    ("ru", "ru"),
    ("sr", "sr"),
    ("sv", "sv"),
    ("th", "th"),
    ("tr", "tr"),
    ("uk", "uk"),
    ("ur", "ur"),
    ("vi", "vi"),
    ("zh", "zh_CN"),
    ("zh-TW", "zh_TW"),
];

/// Older spellings of a language segment, which redirect to the current one
pub static ALIASES: [(&str, &str); 8] = [
    ("en-US", "en"),
    ("en_US", "en"),
    ("es-ES", "es"),
    ("sv-SV", "sv"),
    ("pt_BR", "pt-BR"),
    ("zh_CN", "zh"),
    ("zh-CN", "zh"),
    ("no", "nb"),
];

pub const FALLBACK_ROUTE: &str = "en";

/// Languages listed in the sitemap, in the PHP app's `supported_locales` order.
pub static SUPPORTED_ROUTES: [&str; 41] = [
    "ar", "bg", "ca", "zh", "zh-TW", "hr", "cs", "nl", "en-GB", "en", "fr", "de", "el", "hi", "he", "hu", "id", "it",
    "ja", "ko", "lv", "lt", "ms", "mn", "fa", "pl", "pt", "pt-BR", "ro", "ru", "sr", "es", "sv", "th", "tr", "uk",
    "ur", "vi", "da", "nb", "eo",
];

pub fn supported_routes() -> impl Iterator<Item = &'static str> {
    SUPPORTED_ROUTES.into_iter()
}

/// Routes served with their own language handling: technical endpoints, OAuth, the frontend API and
/// the app's own Rust-only pages that have no localized URLs.
const IGNORED_SEGMENTS: &[&str] = &[
    "discord",
    "bot-login",
    "oauth",
    "frontend",
    "horizon",
    "status",
    "sitemap.xml",
    "robots.txt",
    "favicon.ico",
    "auth",
    "welcome",
    "localization",
    "up",
];

/// The localization rules this site registers with the i18n package.
pub fn routing() -> LocaleRouting {
    LocaleRouting::new(&ROUTES)
        .with_aliases(&ALIASES)
        .with_ignored_segments(IGNORED_SEGMENTS)
        .with_fallback(FALLBACK_ROUTE)
}

fn configured() -> LocaleRouting {
    locale_routing().unwrap_or_else(routing)
}

pub fn is_route(segment: &str) -> bool {
    configured().is_language(segment)
}

pub fn current_route(alias: &str) -> Option<&'static str> {
    configured().canonical_key(alias)
}

pub fn route_for_locale(locale: &str) -> Option<&'static str> {
    configured().key_for_locale(locale)
}

/// The language segment of a URL for any spelling of a locale: `en_GB` and `en-GB` both give `en-GB`, and the outdated
/// aliases resolve to the current segment.
pub fn url_segment(code: &str) -> Option<&'static str> {
    configured().canonical_key(code)
}

/// The language segment the current request's URL or browser asks for
pub fn url_segment_for_request(request: &Request) -> &'static str {
    url_locale()
        .and_then(|segment| configured().canonical_key(&segment))
        .or_else(|| url_segment(for_request(request)))
        .unwrap_or(FALLBACK_ROUTE)
}

/// The language's code on Crowdin, where a few languages carry a region the URL leaves out
pub fn crowdin_code(route: &str) -> &str {
    match route {
        "es" => "es-ES",
        "nb" => "no",
        "pt" => "pt-PT",
        "sr" => "sr-CS",
        "sv" => "sv-SE",
        "ur" => "ur-PK",
        "zh" => "zh-CN",
        other => other,
    }
}

pub fn routes() -> impl Iterator<Item = (&'static str, &'static str)> {
    configured().languages().iter().copied()
}

/// The URL of every language, including the outdated spellings that redirect
pub fn paths() -> impl Iterator<Item = String> {
    configured()
        .languages()
        .iter()
        .map(|(route, _)| route)
        .chain(configured().aliases().iter().map(|(alias, _)| alias))
        .map(|segment| format!("/{segment}"))
}

/// The page of a language (`/en`), which the page cache serves to every visitor
pub fn is_language_home(path: &str) -> bool {
    is_route(first_segment(path)) && path.trim_matches('/') == first_segment(path)
}

pub fn first_segment(path: &str) -> &str {
    path.trim_start_matches('/').split('/').next().unwrap_or_default()
}

/// The catalog locale the current request is shown in, as set by the locale routing middleware.
pub fn for_request(request: &Request) -> &'static str {
    let current = locale();
    configured()
        .languages()
        .iter()
        .find(|(_, candidate)| *candidate == current.as_str())
        .map(|(_, locale)| *locale)
        .unwrap_or_else(|| {
            let resolved = translator().resolve_locale(request.header("accept-language"));
            configured()
                .languages()
                .iter()
                .find(|(_, locale)| *locale == resolved)
                .map(|(_, locale)| *locale)
                .unwrap_or(FALLBACK_ROUTE)
        })
}
