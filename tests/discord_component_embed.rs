use app::support::discord_component_embed::{Button, Embed, build, escape_markdown, is_linkable_text};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const BUTTONS: [Button; 3] = [
    Button {
        label: "Add to Server",
        url: "https://hammertime.cyou/add-bot/guild",
    },
    Button {
        label: "Add to My Apps",
        url: "https://hammertime.cyou/add-bot/user",
    },
    Button {
        label: "Support Server",
        url: "https://hammertime.cyou/discord",
    },
];

fn embed<'a>(buttons: &'a [Button<'a>]) -> Embed<'a> {
    Embed {
        site_name: "hammertime.cyou",
        title: "HammerTime",
        description: "Generate timestamp indicators for Discord chat messages",
        url: "https://hammertime.cyou/en",
        image_url: Some("https://hammertime.cyou/logos/social.png"),
        buttons,
    }
}

fn components(embed: &Embed) -> Vec<Value> {
    let payload: Value = serde_json::from_str(&build(embed).expect("within the size limit")).unwrap();

    payload["component"]["components"].as_array().unwrap().clone()
}

fn types(components: &[Value]) -> Vec<i64> {
    components
        .iter()
        .map(|component| component["type"].as_i64().unwrap())
        .collect()
}

#[test]
fn the_top_level_is_a_single_container_with_the_theme_accent_color() {
    let payload: Value = serde_json::from_str(&build(&embed(&BUTTONS)).unwrap()).unwrap();

    assert_eq!(payload.as_object().unwrap().keys().collect::<Vec<_>>(), ["component"]);
    assert_eq!(payload["component"]["type"], 17);
    assert_eq!(payload["component"]["accent_color"], 0x5865F2);
}

#[test]
fn the_header_linked_headline_banner_divider_and_buttons_come_in_order() {
    let components = components(&embed(&BUTTONS));

    assert_eq!(types(&components), [10, 10, 12, 14, 1]);
    assert_eq!(components[0]["content"], "-# hammertime.cyou");
    assert_eq!(
        components[1]["content"],
        "## [HammerTime](https://hammertime.cyou/en)\nGenerate timestamp indicators for Discord chat messages"
    );
    assert_eq!(
        components[2]["items"][0]["media"]["url"],
        "https://hammertime.cyou/logos/social.png"
    );
    assert_eq!(components[3], json!({ "type": 14, "divider": true, "spacing": 1 }));
}

#[test]
fn buttons_are_link_buttons_with_only_the_allowed_keys() {
    let components = components(&embed(&BUTTONS));
    let buttons = components.last().unwrap()["components"].as_array().unwrap();

    assert_eq!(buttons.len(), 3);
    for button in buttons {
        assert_eq!(button["type"], 2);
        assert_eq!(button["style"], 5);
        assert!(
            button
                .as_object()
                .unwrap()
                .keys()
                .all(|key| ["id", "type", "url", "style", "label", "emoji", "disabled"].contains(&key.as_str()))
        );
    }
}

#[test]
fn the_banner_is_left_out_without_an_image() {
    let without_image = Embed {
        image_url: None,
        ..embed(&BUTTONS)
    };

    assert_eq!(types(&components(&without_image)), [10, 10, 14, 1]);
}

#[test]
fn the_divider_and_action_row_are_left_out_without_valid_buttons() {
    let invalid = [
        Button {
            label: "",
            url: "https://hammertime.cyou",
        },
        Button {
            label: "Relative",
            url: "/discord",
        },
    ];

    assert_eq!(types(&components(&embed(&invalid))), [10, 10, 12]);
}

#[test]
fn there_are_at_most_five_buttons() {
    let urls: Vec<String> = (1..=7)
        .map(|number| format!("https://hammertime.cyou/{number}"))
        .collect();
    let labels: Vec<String> = (1..=7).map(|number| format!("Button {number}")).collect();
    let buttons: Vec<Button> = urls
        .iter()
        .zip(&labels)
        .map(|(url, label)| Button { label, url })
        .collect();

    let components = components(&embed(&buttons));

    assert_eq!(components.last().unwrap()["components"].as_array().unwrap().len(), 5);
}

#[test]
fn a_headline_discord_would_not_render_as_a_masked_link_is_not_linked() {
    let looks_like_a_url = Embed {
        title: "hammertime.cyou",
        ..embed(&BUTTONS)
    };

    assert!(
        components(&looks_like_a_url)[1]["content"]
            .as_str()
            .unwrap()
            .starts_with("## hammertime.cyou")
    );
    assert!(is_linkable_text("HammerTime"));
    assert!(!is_linkable_text("a\u{3164}b"));
}

#[test]
fn markdown_in_the_description_is_escaped() {
    let description = Embed {
        description: "Time *stamps* for <Discord>",
        ..embed(&BUTTONS)
    };

    assert!(
        components(&description)[1]["content"]
            .as_str()
            .unwrap()
            .ends_with(r"Time \*stamps\* for \<Discord\>")
    );
    assert_eq!(escape_markdown("a_b"), r"a\_b");
}

#[test]
fn a_payload_over_the_size_limit_is_none() {
    let long = "a".repeat(4000);

    assert!(
        build(&Embed {
            description: &long,
            ..embed(&BUTTONS)
        })
        .is_none()
    );
}

#[test]
fn nothing_in_the_payload_can_close_the_script_tag_it_is_placed_in() {
    let hostile = Embed {
        title: "</script><script>alert(1)</script>",
        ..embed(&BUTTONS)
    };
    let encoded = build(&hostile).unwrap();

    assert!(!encoded.contains('<') && !encoded.contains('>') && !encoded.contains('&') && !encoded.contains('\''));
    let payload: Value = serde_json::from_str(&encoded).unwrap();
    assert!(
        payload["component"]["components"][1]["content"]
            .as_str()
            .unwrap()
            .contains("alert")
    );
}

/// The payload of the page's embed, which is JSON in a script tag
fn payload_of(html: &str) -> Value {
    let start = html
        .find(r#"<script type="application/json" id="discord:component-embed">"#)
        .expect("the page carries an embed");
    let rest = &html[start..];
    let begin = rest.find('>').unwrap() + 1;
    let end = rest.find("</script>").unwrap();

    serde_json::from_str(&rest[begin..end]).unwrap()
}

fn banner_of(payload: &Value) -> String {
    payload["component"]["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|component| component["type"] == 12)
        .unwrap()["items"][0]["media"]["url"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[laravel::test]
async fn the_home_page_carries_an_embed_with_picker_api_and_bot_buttons(app: Application) {
    let html = app.get("/en").await.assert_ok().text();
    let payload = payload_of(&html);

    assert!(html.contains("/logos/social.png?v=2"));
    assert!(banner_of(&payload).ends_with("/logos/social.png?v=2"));
    let buttons = payload["component"]["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|component| component["type"] == 1)
        .unwrap()["components"]
        .as_array()
        .unwrap()
        .iter()
        .map(|button| button["label"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(buttons, ["Timestamp Picker", "API", "Discord App"]);
}

#[laravel::test]
async fn other_named_pages_use_their_own_social_image(app: Application) {
    for (uri, file) in [
        ("/en/api", "social-api.png"),
        ("/en/app", "social-app.png"),
        ("/en/legal", "social-legal.png"),
        ("/en/design", "social-design.png"),
        ("/en/add-bot", "social-add-bot.png"),
    ] {
        let html = app.get(uri).await.assert_ok().text();

        assert!(
            html.contains(&format!("/logos/{file}?v=2")),
            "{uri} should reference {file}"
        );
        assert!(
            banner_of(&payload_of(&html)).ends_with(&format!("/logos/{file}?v=2")),
            "{uri} banner"
        );
    }
}
