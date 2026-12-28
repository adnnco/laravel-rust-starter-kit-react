use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register")
        .has("passwordRules");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/register")
        .form([
            ("name", "Test User"),
            ("email", "Test@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await;

    let user = User::query()
        .filter(User::email.eq("test@example.com"))
        .first_or_fail()
        .await?;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    assert!(user.email_verified_at.is_none());
    mail.assert_queued_to::<VerificationEmail>(&user.email);

    Ok(())
}

#[laravel::test]
async fn an_email_can_only_be_registered_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", user.email.as_str()),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registration_attempts_are_throttled(app: Application) {
    for _ in 0..6 {
        app.post("/register")
            .form([("email", "test@example.com")])
            .await
            .assert_invalid(&["name", "password"]);
    }

    app.post("/register")
        .form([("email", "test@example.com")])
        .await
        .assert_too_many_requests();
}
