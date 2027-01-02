//! The frontend builds URLs from `resources/js/ziggy/routes.json` and checks route names against `resources/js/types/routes.d.ts`.
//! Both are generated from the application's real route table, with `cargo run -- ziggy:generate`.
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_routes_the_frontend_knows_are_up_to_date(app: Application) {
    app.command("ziggy:generate --check").await.assert_successful();
}
