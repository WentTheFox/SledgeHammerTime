use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use serde_json::{Map, Value};

pub use super::message::{Args, format};

pub const DEFAULT_LOCALE: &str = "en";

static CATALOGS: OnceLock<HashMap<String, Value>> = OnceLock::new();

/// Picks the best available locale for an `Accept-Language` header, falling back to English.
pub fn resolve_locale(accept_language: Option<&str>) -> &'static str {
    let catalogs = catalogs();

    let mut candidates: Vec<(f32, &str)> = accept_language
        .unwrap_or_default()
        .split(',')
        .filter_map(|entry| {
            let mut parts = entry.split(';');
            let tag = parts.next()?.trim();
            let quality = parts
                .find_map(|parameter| parameter.trim().strip_prefix("q=")?.parse().ok())
                .unwrap_or(1.0);

            Some((quality, tag))
        })
        .collect();

    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    candidates
        .iter()
        .find_map(|(_, tag)| {
            let language = tag.split('-').next()?;

            [tag.replace('-', "_").as_str(), language]
                .into_iter()
                .find_map(|code| catalogs.get_key_value(code))
                .map(|(locale, _)| locale.as_str())
        })
        .unwrap_or(DEFAULT_LOCALE)
}

/// Translates a dotted key such as `timestampPicker.picker.label.date`, returning the key itself when it is missing.
pub fn trans(locale: &str, key: &str, args: Args) -> String {
    match lookup(locale, key).or_else(|| lookup(DEFAULT_LOCALE, key)) {
        Some(Value::String(message)) => format(locale, message, args),
        _ => key.to_owned(),
    }
}

/// Returns whole namespaces (one per `lang/<locale>/<namespace>.json` file) with English filling any gaps,
/// ready to share as props for the frontend to format.
pub fn namespaces(locale: &str, names: &[&str]) -> Value {
    names
        .iter()
        .filter_map(|name| {
            let mut merged = lookup(DEFAULT_LOCALE, name)?.clone();

            if locale != DEFAULT_LOCALE
                && let Some(localized) = lookup(locale, name)
            {
                merge(&mut merged, localized);
            }

            Some(((*name).to_owned(), merged))
        })
        .collect::<Map<_, _>>()
        .into()
}

fn lookup(locale: &str, key: &str) -> Option<&'static Value> {
    key.split('.')
        .try_fold(catalogs().get(locale)?, |node, segment| node.get(segment))
}

fn merge(base: &mut Value, overlay: &Value) {
    match (base, overlay) {
        (Value::Object(base), Value::Object(overlay)) => {
            for (key, value) in overlay {
                match base.get_mut(key) {
                    Some(existing) => merge(existing, value),
                    None => {
                        base.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (base, overlay) => *base = overlay.clone(),
    }
}

fn catalogs() -> &'static HashMap<String, Value> {
    CATALOGS.get_or_init(|| load(&laravel::config().app.base_path.join("lang")))
}

fn load(directory: &Path) -> HashMap<String, Value> {
    let Ok(entries) = fs::read_dir(directory) else {
        tracing::warn!(directory = %directory.display(), "translations directory is missing");
        return HashMap::new();
    };

    entries
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let locale = entry.file_name().into_string().ok()?;
            let namespaces = load_locale(&entry.path());

            (!namespaces.is_empty()).then(|| (locale, Value::Object(namespaces)))
        })
        .collect()
}

fn load_locale(directory: &Path) -> Map<String, Value> {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| {
            let path = file.path();

            if path.extension()? != "json" {
                return None;
            }

            let namespace = path.file_stem()?.to_str()?.to_owned();

            match fs::read_to_string(&path).map(|contents| serde_json::from_str(&contents)) {
                Ok(Ok(messages)) => Some((namespace, messages)),
                Ok(Err(error)) => {
                    tracing::error!(path = %path.display(), %error, "invalid translation file");
                    None
                }
                Err(error) => {
                    tracing::error!(path = %path.display(), %error, "unreadable translation file");
                    None
                }
            }
        })
        .collect()
}
