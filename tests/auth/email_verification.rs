use app::models::User;
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_are_sent_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/email/verify");

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/VerifyEmail");

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();

    app.get(&emails[0].mailable().url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    assert!(User::find_or_fail(user.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn a_verification_link_only_works_for_the_user_it_was_sent_to(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let other = User::factory().unverified().create().await?;

    app.post("/email/verification-notification").acting_as(&user).await;

    let emails = mail.queued::<VerificationEmail>();

    app.get(&emails[0].mailable().url)
        .acting_as(&other)
        .await
        .assert_forbidden();

    assert!(!User::find_or_fail(other.id).await?.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn verified_users_skip_verification(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.get("/email/verify")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    mail.assert_nothing_sent();

    Ok(())
}
