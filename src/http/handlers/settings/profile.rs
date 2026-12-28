use laravel::auth::{Auth, EmailVerification, MustVerifyEmail};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::mail;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::success_toast;
use crate::http::handlers::welcome;
use crate::mail::EmailChanged;
use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
    /// Required only when the email changes, because whoever controls the email can reset the password.
    #[fill(skip)]
    current_password: Option<Password>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteProfile {
    #[validate(required, current_password)]
    #[allow(dead_code)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("Settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { ..form }).await?;
    } else {
        let confirmed = match &form.current_password {
            Some(password) => auth.check_password(password).await?,
            None => false,
        };

        if !confirmed {
            invalid!(current_password => "Enter your current password to change your email address.");
        }

        let previous_email = user.has_verified_email().then(|| user.email.clone());

        update!(user {
            email_verified_at: None,
            ..form
        })
        .await?;

        verification.send_link(&user).await?;

        if let Some(previous_email) = previous_email {
            mail::to(previous_email)
                .queue(EmailChanged {
                    name: user.name.clone(),
                })
                .await?;
        }
    }

    success_toast("Profile updated.")?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    Valid(_): Valid<DeleteProfile>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    inertia.clear_history();

    Ok(redirect!(welcome::show))
}
