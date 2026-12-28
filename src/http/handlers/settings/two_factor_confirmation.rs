use laravel::auth::TwoFactor;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: Password,
}

pub async fn store(two_factor: TwoFactor<User>, Valid(form): Valid<ConfirmTwoFactor>) -> laravel::Result<Redirect> {
    two_factor.confirm(&form.code).await?;

    Ok(Redirect::back())
}
