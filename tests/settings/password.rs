use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_not_change_a_password(app: Application) {
    app.put("/settings/password").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await;

    response
        .assert_redirect()
        .assert_valid(&["current_password", "password"]);

    app.get("/settings/profile")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .flash("toast", json!({ "type": "success", "message": "Password updated." }));

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn changing_a_password_requires_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .from("/settings/security")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["current_password"]);

    Ok(())
}
