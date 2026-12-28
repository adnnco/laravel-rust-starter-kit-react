use laravel::auth::TwoFactor;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::User;

pub async fn edit(user: Authenticated<User>, two_factor: TwoFactor<User>) -> laravel::Result<Page> {
    let two_factor_setup = match two_factor.pending()? {
        Some(setup) => Some(json!({ "qrCode": setup.qr_code_svg()?, "key": setup.secret() })),
        None => None,
    };

    let recovery_codes = user.two_factor.as_ref().map(|credentials| credentials.recovery_codes());

    Ok(inertia::render(
        "Settings/Security",
        props! {
            passwordRules => PASSWORD_RULES,
            twoFactorSetup => two_factor_setup,
            recoveryCodes => recovery_codes,
        },
    ))
}
