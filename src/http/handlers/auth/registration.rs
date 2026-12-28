use laravel::auth::events::Registered;
use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use super::PASSWORD_RULES;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input(fills = User)]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! { passwordRules => PASSWORD_RULES })
}

pub async fn store(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Registration>,
) -> laravel::Result<Redirect> {
    let user = create!(User { ..form }).await?;

    laravel::event::dispatch(Registered { user: user.clone() }).await?;

    auth.login(&user).await?;

    verification.send_link(&user).await?;

    Ok(redirect!(dashboard::show))
}
