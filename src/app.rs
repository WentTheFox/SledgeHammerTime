use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, cache_page, example_middleware, track_page_views};
use crate::models::User;
use crate::routes;
use crate::support::discord::{Crowdin, DISCORD_LINK, Discord};

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            app.social().extend("discord", |_| Discord);
            // The same Discord application again, with its own redirect URI for people who are already logged in
            app.social().extend(DISCORD_LINK, |_| Discord);
            app.social().extend("crowdin", |_| Crowdin);
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .routes(routes::internal::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                // The page cache wraps Inertia: the page only turns into HTML (and is server-rendered) at the end of this chain
                web.append(track_page_views)
                    .append(cache_page)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
