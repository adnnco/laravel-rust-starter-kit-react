use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequirePassword, RequireVerifiedEmail};
use laravel::head::Head;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification, password_confirmation, password_reset_links, password_resets, registration, sessions,
    two_factor_challenge,
};
use crate::http::handlers::settings::{
    password, profile, recovery_codes, security, two_factor, two_factor_confirmation,
};
use crate::http::handlers::{dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(guest_routes);
    route.middleware(Authenticate).group(authenticated_routes);

    route.fallback(async || laravel::abort(404));
}

fn guest_routes(route: &mut Router) {
    route.get("/login", sessions::create).with_head(title("Log in"));
    route.post("/login", sessions::store);

    route
        .get("/register", registration::create)
        .with_head(title("Register"));
    route
        .post("/register", registration::store)
        .middleware(Throttle::per_minute(6).bucket("registration"));

    route
        .get("/forgot-password", password_reset_links::create)
        .with_head(title("Forgot password"));
    route
        .post("/forgot-password", password_reset_links::store)
        .middleware(Throttle::per_minute(6).bucket("password-reset-links"));

    route
        .get("/reset-password/{token}", password_resets::create)
        .with_head(title("Reset password"));
    route
        .post("/reset-password", password_resets::store)
        .middleware(Throttle::per_minute(6).bucket("password-resets"));

    route
        .get("/two-factor-challenge", two_factor_challenge::create)
        .with_head(title("Two-factor authentication"));
    route.post("/two-factor-challenge", two_factor_challenge::store);
}

fn authenticated_routes(route: &mut Router) {
    route.post("/logout", sessions::destroy);

    route
        .get("/email/verify", email_verification::show)
        .with_head(title("Email verification"));
    route
        .get("/email/verify/{id}/{hash}", email_verification::update)
        .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    route
        .post("/email/verification-notification", email_verification::store)
        .middleware(Throttle::per_minute(6).bucket("verification-resend"));

    route
        .get("/user/confirm-password", password_confirmation::create)
        .with_head(title("Confirm password"));
    route
        .post("/user/confirm-password", password_confirmation::store)
        .middleware(Throttle::per_minute(6).bucket("password-confirmation"));

    route.redirect("/settings", "/settings/profile");
    route
        .get("/settings/profile", profile::edit)
        .with_head(title("Profile settings"));
    route
        .patch("/settings/profile", profile::update)
        .middleware(Throttle::per_minute(6).bucket("profile-update"));

    route.middleware(RequireVerifiedEmail).group(verified_routes);
}

fn verified_routes(route: &mut Router) {
    route.get("/dashboard", dashboard::show).with_head(title("Dashboard"));

    route
        .delete("/settings/profile", profile::destroy)
        .middleware(Throttle::per_minute(6).bucket("profile-delete"));

    route
        .put("/settings/password", password::update)
        .middleware(Throttle::per_minute(6).bucket("password-update"));

    route
        .inertia("/settings/appearance", "Settings/Appearance")
        .with_head(title("Appearance settings"));

    route.middleware(RequirePassword::default()).group(|route| {
        route
            .get("/settings/security", security::edit)
            .with_head(title("Security settings"));

        route.post("/user/two-factor-authentication", two_factor::store);
        route.delete("/user/two-factor-authentication", two_factor::destroy);
        route.post(
            "/user/confirmed-two-factor-authentication",
            two_factor_confirmation::store,
        );
        route.post("/user/two-factor-recovery-codes", recovery_codes::store);
    });
}

fn title(title: &str) -> Head {
    Head::new().title(title)
}
