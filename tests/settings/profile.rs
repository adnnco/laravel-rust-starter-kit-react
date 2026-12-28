use app::mail::EmailChanged;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_not_see_the_profile_page(app: Application) {
    app.get("/settings/profile").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_can_not_update_a_profile(app: Application) {
    app.patch("/settings/profile")
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn guests_can_not_delete_an_account(app: Application) {
    app.delete("/settings/profile")
        .form([("password", "password")])
        .await
        .assert_redirect_to("/login");
}

#[laravel::test]
async fn the_profile_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Profile")
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password")
        .missing("auth.user.two_factor");

    Ok(())
}

#[laravel::test]
async fn changing_the_email_requires_verifying_it_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let previous_email = user.email.clone();

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", "Test@Example.com"),
            ("current_password", "password"),
        ])
        .await
        .assert_redirect_to("/settings/profile");

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Test User");
    assert_eq!(user.email, "test@example.com");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_to::<VerificationEmail>("test@example.com");
    mail.assert_queued_to::<EmailChanged>(&previous_email);

    Ok(())
}

#[laravel::test]
async fn changing_the_email_requires_the_current_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "test@example.com")])
        .await
        .assert_invalid(&["current_password"]);

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([
            ("name", "Test User"),
            ("email", "test@example.com"),
            ("current_password", "wrong-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    assert_eq!(User::find_or_fail(user.id).await?.email, user.email);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn profile_updates_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.patch("/settings/profile")
            .acting_as(&user)
            .form([("name", "Test User"), ("email", user.email.as_str())])
            .await
            .assert_redirect_to("/settings/profile");
    }

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn keeping_the_email_keeps_it_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/settings/profile");

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "Test User");
    assert!(user.email_verified_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn an_email_must_be_unique_regardless_of_case(app: Application) -> laravel::Result<()> {
    create!(User::factory() {
        email: "taken@example.com"
    })
    .await?;
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .from("/settings/profile")
        .acting_as(&user)
        .form([("name", "Test User"), ("email", "Taken@Example.com")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_requires_the_correct_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.assert_model_exists(&user).await;

    Ok(())
}

#[laravel::test]
async fn account_deletion_attempts_are_throttled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..6 {
        app.delete("/settings/profile")
            .acting_as(&user)
            .form([("password", "wrong-password")])
            .await
            .assert_invalid(&["password"]);
    }

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_too_many_requests();

    app.assert_model_exists(&user).await;

    Ok(())
}
