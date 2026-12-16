use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel_rust_i18n::laravel::set_locale;

use crate::support::locales;

/// The language of the URL, or the browser's, becomes the locale of everything that handles the request
#[middleware]
pub async fn use_request_locale(request: Request, next: Next) -> Response {
    set_locale(locales::for_request(&request));

    next.run(request).await
}
