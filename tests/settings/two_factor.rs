use app::models::User;
use laravel::auth::TwoFactorCredentials;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_security_page_requires_a_confirmed_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/security")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    app.get("/settings/security")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Security")
        .equals("twoFactorSetup", Value::Null)
        .equals("recoveryCodes", Value::Null);

    Ok(())
}

#[laravel::test]
async fn guests_can_not_manage_two_factor_authentication(app: Application) {
    app.get("/settings/security").await.assert_redirect_to("/login");
    app.post("/user/two-factor-authentication")
        .await
        .assert_redirect_to("/login");
    app.delete("/user/two-factor-authentication")
        .await
        .assert_redirect_to("/login");
    app.post("/user/confirmed-two-factor-authentication")
        .await
        .assert_redirect_to("/login");
    app.post("/user/two-factor-recovery-codes")
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn managing_two_factor_authentication_requires_a_confirmed_password(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() { two_factor: &credentials }).await?;

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .await
        .assert_redirect_to("/user/confirm-password");

    let user = User::find_or_fail(user.id).await?;
    let current = user.two_factor.as_ref().expect("two-factor is still enabled");

    assert_eq!(current.recovery_codes(), credentials.recovery_codes());

    Ok(())
}

#[laravel::test]
async fn an_invalid_code_does_not_enable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let setup = app
        .post("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .await;

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .form([("code", "invalid-code")])
        .await
        .assert_invalid(&["code"]);

    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn users_can_enable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let setup = app
        .post("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .await;

    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    app.post("/user/confirmed-two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .with_cookies_from(&setup)
        .form([("code", setup.two_factor_code())])
        .await
        .assert_redirect()
        .assert_valid(&["code"]);

    let user = User::find_or_fail(user.id).await?;

    assert!(user.has_two_factor());

    app.get("/settings/security")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_inertia()
        .has_count("recoveryCodes", 8);

    Ok(())
}

#[laravel::test]
async fn users_can_regenerate_their_recovery_codes(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() { two_factor: &credentials }).await?;

    app.post("/user/two-factor-recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let current = user.two_factor.as_ref().expect("two-factor is still enabled");

    assert_ne!(current.recovery_codes(), credentials.recovery_codes());

    Ok(())
}

#[laravel::test]
async fn users_can_disable_two_factor_authentication(app: Application) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let user = create!(User::factory() { two_factor: &credentials }).await?;

    app.delete("/user/two-factor-authentication")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_redirect();

    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}
