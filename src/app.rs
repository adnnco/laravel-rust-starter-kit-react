use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, share_appearance};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            // Local HTTPS proxies such as Herd terminate TLS, and redirects must keep the https scheme...
            if config.app.env.is_local() {
                middleware.trust_proxies(["127.0.0.1", "::1"]);
            }

            middleware.replace(EncryptCookies::except(["appearance", "sidebar_state"]));

            middleware.web(|web| {
                web.append(share_appearance)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
