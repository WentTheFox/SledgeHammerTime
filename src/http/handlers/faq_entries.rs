use std::collections::HashMap;

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::FaqEntry;
use crate::support::discord_markdown::{self, Mentions};

#[laravel::input]
#[validate(anyone)]
pub struct Faq {
    #[validate(required)]
    entries: Vec<Entry>,
    channels: Option<Vec<Mentioned>>,
    users: Option<Vec<Mentioned>>,
    roles: Option<Vec<Mentioned>>,
    #[validate(digits_between(1, 20))]
    guild_id: String,
}

#[laravel::input]
pub struct Entry {
    #[validate(min_value(0), max_value(9999))]
    identifier: i32,
    #[validate(required, min_length(1), max_length(255))]
    topic: String,
    #[validate(required, min_length(1), max_length(2000))]
    source_text: String,
}

#[laravel::input]
pub struct Mentioned {
    #[validate(digits_between(1, 20))]
    id: String,
    #[validate(required, min_length(1), max_length(100))]
    name: String,
}

fn by_id(mentions: Option<Vec<Mentioned>>) -> HashMap<String, String> {
    mentions
        .unwrap_or_default()
        .into_iter()
        .map(|mention| (mention.id, mention.name))
        .collect()
}

/// The bot uploads the questions of the Discord server, which replace the ones shown on the picker page
pub async fn update(Valid(faq): Valid<Faq>) -> laravel::Result<Json<Value>> {
    let mentions = Mentions {
        channels: by_id(faq.channels),
        users: by_id(faq.users),
        roles: by_id(faq.roles),
        guild_id: Some(faq.guild_id),
    };
    let count = faq.entries.len();

    db::transaction(async |_| {
        db::query!("DELETE FROM faq_entries").delete().await?;

        for entry in &faq.entries {
            create!(FaqEntry {
                identifier: entry.identifier,
                topic: entry.topic.as_str(),
                source_text: entry.source_text.as_str(),
                converted_html: discord_markdown::convert(&entry.source_text, &mentions),
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Json(json!({ "count": count })))
}
