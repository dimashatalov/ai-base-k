use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn guests_are_redirected_to_login_from_the_library(app: Application) {
    app.get("/admin").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn administrators_can_sign_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        password: "test-password-with-at-least-sixteen-characters",
    })
    .await?;

    let response = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "test-password-with-at-least-sixteen-characters"),
        ])
        .await;

    response.assert_redirect_to("/admin").assert_authenticated_as(&user);

    Ok(())
}
