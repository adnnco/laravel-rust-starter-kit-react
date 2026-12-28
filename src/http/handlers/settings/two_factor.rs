use laravel::auth::TwoFactor;
use laravel::prelude::*;

use crate::models::User;

pub async fn store(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.enable().await?;

    Ok(Redirect::back())
}

pub async fn destroy(two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    two_factor.disable().await?;

    Ok(Redirect::back())
}
