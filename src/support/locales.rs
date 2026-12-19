use laravel::prelude::*;
use laravel_rust_i18n::laravel::translator;

/// The language segment of a URL and the catalog locale it shows, e.g. `/zh` shows `zh_CN`
const ROUTES: [(&str, &str); 42] = [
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
const ALIASES: [(&str, &str); 8] = [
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

pub fn is_route(segment: &str) -> bool {
    ROUTES.iter().any(|(route, _)| *route == segment)
}

pub fn current_route(alias: &str) -> Option<&'static str> {
    ALIASES.iter().find(|(old, _)| *old == alias).map(|(_, route)| *route)
}

pub fn route_for_locale(locale: &str) -> Option<&'static str> {
    ROUTES
        .iter()
        .find(|(_, candidate)| *candidate == locale)
        .map(|(route, _)| *route)
}

/// The language segment of a URL for any spelling of a locale: `en_GB` and `en-GB` both give `en-GB`, and the outdated
/// aliases resolve to the current segment.
pub fn url_segment(locale: &str) -> Option<&'static str> {
    if let Some(route) = current_route(locale) {
        return Some(route);
    }
    if let Some((route, _)) = ROUTES.iter().find(|(route, _)| *route == locale) {
        return Some(*route);
    }

    route_for_locale(locale)
}

/// The language segment the current request's URL or browser asks for
pub fn url_segment_for_request(request: &Request) -> &'static str {
    url_segment(for_request(request)).unwrap_or(FALLBACK_ROUTE)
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
    ROUTES.into_iter()
}

/// The URL of every language, including the outdated spellings that redirect
pub fn paths() -> impl Iterator<Item = String> {
    ROUTES
        .iter()
        .map(|(route, _)| route)
        .chain(ALIASES.iter().map(|(alias, _)| alias))
        .map(|segment| format!("/{segment}"))
}

/// The page of a language (`/en`), which the page cache serves to every visitor
pub fn is_language_home(path: &str) -> bool {
    is_route(first_segment(path)) && path.trim_matches('/') == first_segment(path)
}

pub fn first_segment(path: &str) -> &str {
    path.trim_start_matches('/').split('/').next().unwrap_or_default()
}

/// The locale a request is shown in: the one in its URL, otherwise the best match for what the browser asks for
pub fn for_request(request: &Request) -> &'static str {
    let from_url = ROUTES.iter().find(|(route, _)| *route == first_segment(request.path()));
    if let Some((_, locale)) = from_url {
        return locale;
    }

    translator().resolve_locale(request.header("accept-language"))
}
