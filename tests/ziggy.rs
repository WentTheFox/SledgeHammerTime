//! The frontend builds URLs from `resources/js/ziggy/routes.json` and checks route names against `resources/js/types/routes.d.ts`.
//! Both are generated from the application's real route table; this test fails when they are out of date. Regenerate them with
//! `UPDATE_ZIGGY=1 cargo test --test ziggy`.
use std::fs;
use std::path::Path;

use laravel::testing::prelude::*;
use laravel_rust_ziggy::Routes;

fn shared_routes(app: &Application) -> Routes {
    // The framework's own routes (workflow callbacks, broadcasting) and the 404 fallback are not the frontend's to link to
    Routes::from_table(app.routes()).filter(|name| !name.starts_with("laravel.") && name != "not_found.show")
}

fn check(path: &str, generated: String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);

    if std::env::var_os("UPDATE_ZIGGY").is_some() {
        fs::write(&path, generated).unwrap();
    } else {
        let committed = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            committed == generated,
            "{} is out of date: regenerate it with `UPDATE_ZIGGY=1 cargo test --test ziggy`",
            path.display()
        );
    }
}

#[laravel::test]
async fn the_routes_the_frontend_builds_urls_from_are_up_to_date(app: Application) {
    let json = serde_json::to_string_pretty(&shared_routes(&app)).unwrap() + "\n";

    check("resources/js/ziggy/routes.json", json);
}

#[laravel::test]
async fn the_route_names_the_frontend_checks_are_up_to_date(app: Application) {
    check("resources/js/types/routes.d.ts", shared_routes(&app).declaration());
}
