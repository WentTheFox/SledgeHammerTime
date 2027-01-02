use laravel::model::create;
use laravel::prelude::*;

use crate::models::BotTimezone;

#[laravel::input]
#[validate(anyone)]
pub struct Timezones {
    #[validate(required, min_items(1), each(required, min_length(1), max_length(64)))]
    timezones: Vec<String>,
}

/// The bot reports the time zone names it knows
pub async fn update(Valid(form): Valid<Timezones>) -> laravel::Result<StatusCode> {
    for name in form.timezones {
        if BotTimezone::first_where(BotTimezone::name.eq(name.as_str()))
            .await?
            .is_none()
        {
            create!(BotTimezone { name: name }).await?;
        }
    }

    Ok(StatusCode::NO_CONTENT)
}
