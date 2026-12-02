use laravel::prelude::*;

use crate::http::handlers::{add_bot, discord, localization, picker, static_pages, status, welcome};
use crate::http::middleware::redirect_to_detected_language;
use crate::support::locales;

pub fn routes(route: &mut Router) {
    route.middleware(redirect_to_detected_language).group(|route| {
        route.get("/", picker::show);

        for path in locales::paths() {
            route.get(&path, picker::show);
        }
    });
    route.get("/status", status::show);
    route.get("/discord", discord::show);
    route.get("/legal", static_pages::legal);
    route.get("/add-bot", static_pages::add_bot);
    route.get("/add-bot/{install_type}", add_bot::show);
    for language in locales::routes().map(|(route_segment, _)| route_segment) {
        route.get(&format!("/{language}/discord"), discord::show);
        route.get(&format!("/{language}/legal"), static_pages::legal);
        route.get(&format!("/{language}/add-bot"), static_pages::add_bot);
        route.get(&format!("/{language}/add-bot/{{install_type}}"), add_bot::show);
    }
    route.get("/welcome", welcome::show);
    route.get("/localization", localization::show);

    route.fallback(async || laravel::abort(404));
}
