use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::config::site::Site;

/// What a setting may hold. Settings are stored as text, whatever they mean.
enum Kind {
    Boolean,
    Choice(&'static [&'static str]),
    /// JSON text of at most this many characters
    Json(usize),
    Date,
}

const SETTINGS: [(&str, Kind); 14] = [
    ("combined-inputs", Kind::Boolean),
    ("custom-date-input", Kind::Boolean),
    ("custom-time-input", Kind::Boolean),
    ("first-day-of-week", Kind::Choice(&["0", "1", "2", "3", "4", "5", "6"])),
    ("flat-ui", Kind::Boolean),
    ("hide-how-to", Kind::Boolean),
    ("hour-cycle", Kind::Choice(&["h12", "h24"])),
    ("light-theme", Kind::Boolean),
    ("local-format-order", Kind::Json(64)),
    ("local-hidden-formats", Kind::Json(64)),
    ("privacy-notice-dismissed-at", Kind::Date),
    ("nlp-input", Kind::Boolean),
    ("sidebar-right", Kind::Boolean),
    ("timezone-sticky-headers", Kind::Boolean),
];

fn is_valid(kind: &Kind, value: &str) -> bool {
    match kind {
        Kind::Boolean => matches!(value, "true" | "false"),
        Kind::Choice(choices) => choices.contains(&value),
        Kind::Json(max) => (2..=*max).contains(&value.len()) && serde_json::from_str::<Value>(value).is_ok(),
        Kind::Date => value.len() <= 40 && value.parse::<laravel::time::Timestamp>().is_ok(),
    }
}

pub type Settings = BTreeMap<String, String>;

/// The settings the visitor's browser saved, which are empty when there is no cookie or it cannot be read
pub fn read(request: &Request) -> Settings {
    let config = laravel::config();

    request
        .cookie(&config.section::<Site>().settings_cookie_name)
        .and_then(|cookie| serde_json::from_str::<Map<String, Value>>(&cookie).ok())
        .map(|settings| {
            settings
                .into_iter()
                .filter_map(|(key, value)| Some((key, value.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default()
}

/// The theme the visitor chose, so the page can be rendered in it. `None` follows the system.
pub fn theme(request: &Request) -> Option<&'static str> {
    read(request)
        .get("light-theme")
        .map(|light| if light == "true" { "light" } else { "dark" })
}

/// Applies what the browser sent over the saved settings: `null` forgets a setting, and unknown names are ignored
pub fn merge(mut saved: Settings, changes: Map<String, Value>) -> Result<Settings, InvalidInput> {
    let mut errors = InvalidInput::new();

    for (key, value) in changes {
        let Some((_, kind)) = SETTINGS.iter().find(|(name, _)| *name == key) else {
            tracing::warn!(%key, "an unsupported local setting was ignored");
            continue;
        };

        match value {
            Value::Null => {
                saved.remove(&key);
            }
            Value::String(value) if is_valid(kind, &value) => {
                saved.insert(key, value);
            }
            _ => {
                errors.add(key.clone(), format!("The {key} setting is not valid."));
            }
        }
    }

    if errors.is_empty() { Ok(saved) } else { Err(errors) }
}
