use laravel_rust_i18n::laravel::translator;
use serde_json::Value;

use crate::support::discord_component_embed::{self, Button, Embed};

/// Bumped when the images are regenerated, so Discord and browsers do not serve their cached copy of the old ones
const IMAGE_VERSION: u8 = 2;

/// The image of the page's component, which the picker's one stands in for on every page that has none of its own
fn image_file(component: &str) -> &'static str {
    match component {
        "Api/IndexComponent" => "social-api.png",
        "BotInfo/IndexComponent" => "social-app.png",
        "Legal/IndexComponent" => "social-legal.png",
        "Design/IndexComponent" => "social-design.png",
        "AddApp/IndexComponent" => "social-add-bot.png",
        _ => "social.png",
    }
}

/// The absolute URL of the Open Graph image for an Inertia page
pub fn image_url(page: &Value) -> String {
    format!(
        "{}/logos/{}?v={IMAGE_VERSION}",
        page["props"]["appUrl"].as_str().unwrap_or_default(),
        image_file(page["component"].as_str().unwrap_or_default()),
    )
}

/// The Discord Component Embed of an Inertia page, ready for the script tag in its head. Error pages have none.
pub fn component_embed(page: &Value) -> Option<String> {
    if page["component"].as_str().is_none_or(|component| component == "Error") {
        return None;
    }

    let props = &page["props"];
    let app_url = props["appUrl"].as_str().unwrap_or_default();
    let locale = props["locale"].as_str().unwrap_or_default();
    let i18n = translator();
    let picker = i18n.trans(locale, "global.notFound.suggestions.picker", &[]);
    let api = i18n.trans(locale, "global.nav.api", &[]);
    let bot = i18n.trans(locale, "botInfo.heading", &[]);
    let (picker_url, api_url, bot_url) = (
        app_url.to_owned(),
        format!("{app_url}/api"),
        format!("{app_url}/add-bot"),
    );
    let buttons = [
        Button {
            label: &picker,
            url: &picker_url,
        },
        Button {
            label: &api,
            url: &api_url,
        },
        Button {
            label: &bot,
            url: &bot_url,
        },
    ];
    let image_url = image_url(page);
    let host = app_url
        .split_once("://")
        .map_or(app_url, |(_, rest)| rest.split('/').next().unwrap_or(rest));

    discord_component_embed::build(&Embed {
        site_name: if host.is_empty() {
            props["name"].as_str().unwrap_or_default()
        } else {
            host
        },
        title: props["name"].as_str().unwrap_or_default(),
        description: props["translations"]["global"]["seoDescription"]
            .as_str()
            .unwrap_or_default(),
        url: props["canonicalUrl"].as_str().unwrap_or_default(),
        image_url: Some(&image_url),
        buttons: &buttons,
    })
}
