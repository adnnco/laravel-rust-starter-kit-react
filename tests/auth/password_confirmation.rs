use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_not_confirm_a_password(app: Application) {
    app.get("/user/confirm-password").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_confirm_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/user/confirm-password")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ConfirmPassword");

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_not_confirmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/user/confirm-password")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}
