use laravel::config::Section;
use laravel::prelude::*;

use crate::config::site::Site;

pub async fn show(site: Section<Site>) -> laravel::Result<Redirect> {
    match &site.discord_invite_url {
        Some(url) => Ok(Redirect::to(url.clone())),
        None => laravel::abort!(404),
    }
}
