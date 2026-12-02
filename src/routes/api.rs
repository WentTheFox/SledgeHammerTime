use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::guards::BotTokens;
use crate::http::handlers::{api, credit_override_reviews};

pub fn routes(route: &mut Router) {
    route.get("/version", api::version);
    route.get("/ntp", api::ntp);

    route.middleware(Authenticate::via::<BotTokens>()).group(|route| {
        route.post("/credit-overrides/{proposal}/review", credit_override_reviews::store);
    });
}
