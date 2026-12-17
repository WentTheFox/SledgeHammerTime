mod content_security_policy;
mod handle_inertia_requests;
mod internal_secret;
mod language;
mod locale;
mod page_cache;
mod page_views;
mod php_session;
mod query_strings;
mod read_only;
mod trace_id;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use content_security_policy::add_content_security_policy;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use internal_secret::internal_service;
pub use language::{redirect_to_detected_language, remember_language, require_language_in_url};
pub use locale::use_request_locale;
pub use page_cache::{cache_page, is_complete_page, is_rendered_by, is_shared_page};
pub use page_views::track_page_views;
pub use php_session::adopt_php_session;
pub use query_strings::clean_query_strings;
pub use read_only::block_writes_in_read_only_mode;
pub use trace_id::{add_trace_id_header, current_trace_id, respect_trace_opt_out};

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
