use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_not_see_the_appearance_page(app: Application) {
    app.get("/settings/appearance").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_appearance_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/Appearance");

    Ok(())
}

#[laravel::test]
async fn the_chosen_appearance_applies_to_the_page(app: Application) {
    app.get("/")
        .cookie("appearance", "dark")
        .await
        .assert_see_html(r#"<html lang="en" class="dark">"#);
}

#[laravel::test]
async fn an_unknown_appearance_falls_back_to_the_system_one(app: Application) {
    app.get("/")
        .cookie("appearance", "purple")
        .await
        .assert_see_html("'system' === 'system'")
        .assert_dont_see("purple");
}
