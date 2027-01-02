use laravel::http::File;

// A route that matches shadows `public/`, and `/{language}` matches every single-segment path, so the files that live at the
// root of `public/` need a route of their own.
pub async fn robots() -> File {
    File::new("public/robots.txt").content_type("text/plain; charset=utf-8")
}

pub async fn favicon() -> File {
    File::new("public/favicon.ico").content_type("image/x-icon")
}
