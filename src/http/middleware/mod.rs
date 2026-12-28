mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn share_appearance(request: Request, next: Next) -> Response {
    let appearance = request
        .cookie("appearance")
        .filter(|appearance| matches!(appearance.as_str(), "light" | "dark"))
        .unwrap_or_else(|| "system".to_owned());

    laravel::view::share("appearance", appearance);

    next.run(request).await
}
