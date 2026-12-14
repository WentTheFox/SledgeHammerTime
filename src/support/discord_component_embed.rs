//! The Discord Component Embed of a page: when a link to the site is posted in Discord, its crawler reads this payload from the
//! page's head and shows it as a Components V2 container instead of the plain Open Graph preview, which stays as the fallback.
//! https://docs.discord.com/developers/link-previews/component-embeds
//!
//! Discord drops the whole payload when any of its rules is broken: the top level is exactly one container (type 17), there are
//! at most 40 components and 3000 bytes (escape sequences count at full length), buttons are link buttons with only the allowed
//! keys, and media URLs are absolute http(s) URLs.
use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};

/// The same as the theme-color meta tag (#5865F2)
const ACCENT_COLOR: u32 = 0x5865F2;
const MAX_BYTES: usize = 3000;
const MAX_BUTTONS: usize = 5;
const MAX_LABEL_CHARS: usize = 80;
const MAX_URL_BYTES: usize = 2048;

const CONTAINER: u8 = 17;
const TEXT_DISPLAY: u8 = 10;
const MEDIA_GALLERY: u8 = 12;
const SEPARATOR: u8 = 14;
const ACTION_ROW: u8 = 1;
const BUTTON: u8 = 2;
const LINK_BUTTON_STYLE: u8 = 5;

static LINKABLE_TEXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[\p{L}\p{M}\p{N} .,:'!?&+\-]+$").expect("a valid pattern"));
// Letters that show as nothing
static HANGUL_FILLERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("[\u{115f}\u{1160}\u{3164}\u{ffa0}]").expect("a valid pattern"));
static DOT_BEFORE_TEXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.\S").expect("a valid pattern"));
static MARKDOWN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\\*_~`|<>\[\]()#]").expect("a valid pattern"));

pub struct Button<'a> {
    pub label: &'a str,
    pub url: &'a str,
}

pub struct Embed<'a> {
    /// Shown as the small header line
    pub site_name: &'a str,
    /// The headline, linked to the page when Discord can show it as a masked link
    pub title: &'a str,
    pub description: &'a str,
    pub url: &'a str,
    /// The banner, left out when there is none
    pub image_url: Option<&'a str>,
    /// Link buttons below the banner
    pub buttons: &'a [Button<'a>],
}

/// The payload as it goes into the page, or `None` when it is over Discord's size limit and the Open Graph tags have to do.
/// `<`, `>`, `&`, `'` and `"` are written as `\u` escapes, so no text in it can close the script tag it is placed in.
pub fn build(embed: &Embed) -> Option<String> {
    let linked = is_linkable_text(embed.title) && is_http_url(embed.url);
    let headline = if linked {
        format!("[{}]({})", embed.title, embed.url)
    } else {
        escape_markdown(embed.title)
    };

    let mut components = vec![
        json!({ "type": TEXT_DISPLAY, "content": format!("-# {}", escape_markdown(embed.site_name)) }),
        json!({
            "type": TEXT_DISPLAY,
            "content": format!("## {headline}\n{}", escape_markdown(embed.description)),
        }),
    ];

    if let Some(image_url) = embed.image_url.filter(|url| is_http_url(url)) {
        components.push(json!({
            "type": MEDIA_GALLERY,
            "items": [{ "media": { "url": image_url }, "description": embed.title }],
        }));
    }

    let buttons: Vec<Value> = embed
        .buttons
        .iter()
        .filter(|button| !button.label.trim().is_empty() && is_http_url(button.url))
        .take(MAX_BUTTONS)
        .map(|button| {
            let label: String = button.label.trim().chars().take(MAX_LABEL_CHARS).collect();

            json!({ "type": BUTTON, "style": LINK_BUTTON_STYLE, "label": label, "url": button.url })
        })
        .collect();
    if !buttons.is_empty() {
        components.push(json!({ "type": SEPARATOR, "divider": true, "spacing": 1 }));
        components.push(json!({ "type": ACTION_ROW, "components": buttons }));
    }

    let payload = json!({
        "component": { "type": CONTAINER, "accent_color": ACCENT_COLOR, "components": components },
    });
    let encoded = escape_for_script(&payload.to_string());

    (encoded.len() <= MAX_BYTES).then_some(encoded)
}

/// Discord does not render a masked link whose text has characters it thinks could hide where it goes, or that looks like a URL.
/// Which ones is not documented, so only text made of letters, numbers and plain punctuation is linked.
pub fn is_linkable_text(text: &str) -> bool {
    LINKABLE_TEXT.is_match(text) && !HANGUL_FILLERS.is_match(text) && !DOT_BEFORE_TEXT.is_match(text)
}

pub fn escape_markdown(text: &str) -> String {
    MARKDOWN.replace_all(text, r"\$0").into_owned()
}

fn is_http_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();

    url.len() <= MAX_URL_BYTES && (lower.starts_with("http://") || lower.starts_with("https://"))
}

fn escape_for_script(json: &str) -> String {
    let mut escaped = String::with_capacity(json.len());
    let mut characters = json.chars();

    while let Some(character) = characters.next() {
        match character {
            '<' => escaped.push_str("\x5cu003C"),
            '>' => escaped.push_str("\x5cu003E"),
            '&' => escaped.push_str("\x5cu0026"),
            '\'' => escaped.push_str("\x5cu0027"),
            // An escaped character stays together with its backslash, so an escaped backslash before the closing quote is not mistaken for an escaped quote
            '\\' => match characters.next() {
                Some('"') => escaped.push_str("\x5cu0022"),
                Some(next) => {
                    escaped.push('\\');
                    escaped.push(next);
                }
                None => escaped.push('\\'),
            },
            other => escaped.push(other),
        }
    }

    escaped
}
