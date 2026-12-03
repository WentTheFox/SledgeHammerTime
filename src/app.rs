use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::site::Site;
use crate::http::middleware::{
    HandleInertiaRequests, add_content_security_policy, add_trace_id_header, block_writes_in_read_only_mode,
    cache_page, clean_query_strings, example_middleware, track_page_views,
};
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
        .with_routing(|routing, config| {
            let login_enabled = config.section::<Site>().login_enabled;
            routing
                .web(move |route| routes::web::routes(route, login_enabled))
                .api(routes::api::routes)
                .routes(routes::internal::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let proxies = &config.section::<Site>().trusted_proxies;
            middleware
                .try_trust_proxies(proxies.split(',').map(str::trim).filter(|proxy| !proxy.is_empty()))
                .expect("TRUSTED_PROXIES must list IP addresses, CIDR ranges or *");

            middleware
                .append(add_trace_id_header)
                .append(add_content_security_policy)
                .append(block_writes_in_read_only_mode);
            middleware.web(|web| {
                // The page cache wraps Inertia: the page only turns into HTML (and is server-rendered) at the end of this chain
                web.append(clean_query_strings)
                    .append(track_page_views)
                    .append(cache_page)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
