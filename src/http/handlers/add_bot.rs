use laravel::config::Section;
use laravel::prelude::*;
use serde::Deserialize;

use crate::config::site::Site;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallType {
    User,
    Guild,
}

/// The route may or may not have a language before it, so the parameters are read by name
#[derive(Deserialize)]
pub struct InstallParams {
    install_type: InstallType,
}

/// Sends the visitor to Discord's install screen for the app, either on their account or in a server
pub async fn show(Params(params): Params<InstallParams>, site: Section<Site>) -> laravel::Result<Redirect> {
    let Some(client_id) = &site.discord_client_id else {
        laravel::abort!(404)
    };
    let (scope, integration_type) = match params.install_type {
        InstallType::User => ("applications.commands", 1),
        InstallType::Guild => ("bot%20applications.commands", 0),
    };

    Ok(Redirect::to(format!(
        "https://discord.com/oauth2/authorize?client_id={client_id}&permissions=0&scope={scope}&integration_type={integration_type}"
    )))
}
