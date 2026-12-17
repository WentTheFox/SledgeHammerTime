use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::model::create;
use laravel::str::Uuid;

use crate::models::{ApiToken, USER_TYPE, User};

/// Who the bot's tokens belong to in tests
pub const CONSOLE_USER_ID: &str = "c0250e00-0000-4000-8000-000000000001";

pub async fn console_user() -> User {
    let id: Uuid = CONSOLE_USER_ID.parse().unwrap();
    if let Some(user) = User::first_where(User::id.eq(id)).await.unwrap() {
        return user;
    }

    create!(User { id, name: "Console" }).await.unwrap()
}

/// Gives a user a token and returns it as it is handed out, `id|secret`
pub async fn token_for(owner: &User, secret: &str, abilities: &[&str]) -> String {
    let token = create!(ApiToken {
        tokenable_type: USER_TYPE,
        tokenable_id: owner.id,
        name: "Test token",
        token: ApiToken::hash(secret),
        abilities: Some(ApiToken::encode_abilities(abilities)),
    })
    .await
    .unwrap();

    format!("{}|{secret}", token.id)
}

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_CONSOLE_USER_UUID", CONSOLE_USER_ID),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("APP_PAGE_CACHE_ENABLED", "false"),
            ("APP_READ_ONLY_FLAG", "/nonexistent/readonly"),
            ("APP_PAGE_CACHE_VERSION", "0"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("DISCORD_CLIENT_ID", ""),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
        ])
        .refresh_database()
}
