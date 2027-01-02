use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};
use laravel_rust_i18n::laravel::{I18nServiceProvider, LocalizedRoutes};
use laravel_rust_ziggy::laravel::{Ziggy, ZiggyServiceProvider};

use crate::config::site::Site;
use crate::http::middleware::{
    HandleInertiaRequests, add_content_security_policy, add_trace_id_header, adopt_php_session,
    block_writes_in_read_only_mode, cache_page, clean_query_strings, example_middleware,
    redirect_guests_before_language, respect_trace_opt_out, track_page_views,
};
use crate::models::Users;
use crate::routes;
use crate::support::discord::{Crowdin, DISCORD_LINK, Discord};
use crate::support::github::Github;
use crate::support::{locales, social_preview, trace_opt_out};
use laravel::view::minijinja::Value;

laravel::db::migrations!(fn migrations = "database/migrations");

fn to_json(page: &Value) -> serde_json::Value {
    serde_json::to_value(page).unwrap_or_default()
}

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers
                .add(I18nServiceProvider::new().with_locale_routing(locales::routing()))
                .add(ZiggyServiceProvider::new());
        })
        .with_config(|config, _| {
            // The framework's own routes (workflow callbacks, broadcasting) and the 404 fallback are not the frontend's to link to
            config.section_mut::<Ziggy>().except = vec!["laravel.*".into(), "not_found.show".into()];
        })
        .with_services(|app| {
            app.social().extend("discord", |_| Discord);
            // The same Discord application again, with its own redirect URI for people who are already logged in
            app.social().extend(DISCORD_LINK, |_| Discord);
            app.social().extend("crowdin", |_| Crowdin);
            app.social().extend("github", |_| Github);
        })
        .with_views(|views, _| {
            views.minijinja(|environment| {
                environment.add_function("social_image_url", |page: Value| {
                    social_preview::image_url(&to_json(&page))
                });
                environment.add_function("discord_component_embed", |page: Value| {
                    social_preview::component_embed(&to_json(&page))
                });
            });
        })
        .with_logging(|logging, config| {
            if let Some(provider) = trace_opt_out::tracer_provider(config) {
                logging.tracer_provider(provider);
            }
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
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

            let extra_hosts = &config.section::<Site>().trusted_hosts;
            if !extra_hosts.trim().is_empty() {
                let app_host = config.app.url.split("://").last().unwrap_or_default();
                let app_host = app_host.split(['/', ':']).next().unwrap_or_default();
                let extra = extra_hosts.split(',').map(str::trim).filter(|host| !host.is_empty());
                middleware.trust_hosts(
                    [app_host.to_owned(), format!("*.{app_host}")]
                        .into_iter()
                        .chain(extra.map(str::to_owned)),
                );
            }

            middleware
                .append(respect_trace_opt_out)
                .append(add_trace_id_header)
                .append(add_content_security_policy)
                .append(block_writes_in_read_only_mode);
            middleware.web(|web| {
                // The page cache wraps Inertia: the page only turns into HTML (and is server-rendered) at the end of this chain
                web.append(adopt_php_session)
                    .append(redirect_guests_before_language)
                    .append(LocalizedRoutes)
                    .append(clean_query_strings)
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
