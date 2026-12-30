use app::models::{PRIMARY_ADMIN_EMAIL, User, UserRole};
use laravel::testing::prelude::*;
use laravel::{ai, db, storage};

#[laravel::test]
async fn installation_creates_only_the_designated_first_administrator(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let embeddings = ai::fake_embeddings();

    app.get("/").await.assert_redirect_to("/install");
    app.get("/install")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Installation/Index")
        .equals("administrator_email", PRIMARY_ADMIN_EMAIL)
        .equals("checks.1.state", "ready")
        .has_count("checks", 4);

    app.post("/install")
        .from("/install")
        .form([
            ("email", PRIMARY_ADMIN_EMAIL),
            ("email_confirmation", PRIMARY_ADMIN_EMAIL),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            (
                "password_confirmation",
                "a-test-password-with-at-least-sixteen-characters",
            ),
        ])
        .await
        .assert_redirect_to("/login");

    let administrator = User::first_where(User::email.eq(PRIMARY_ADMIN_EMAIL))
        .await?
        .expect("administrator should be created");
    assert_eq!(administrator.role, UserRole::Administrator.as_str());
    assert!(administrator.is_primary_admin);
    app.get("/install").await.assert_redirect_to("/login");
    app.get("/").await.assert_redirect_to("/admin");

    app.post("/install")
        .from("/install")
        .form([
            ("email", PRIMARY_ADMIN_EMAIL),
            ("email_confirmation", PRIMARY_ADMIN_EMAIL),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            (
                "password_confirmation",
                "a-test-password-with-at-least-sixteen-characters",
            ),
        ])
        .await
        .assert_redirect_to("/login");
    assert_eq!(
        User::query()
            .filter(User::role.eq(UserRole::Administrator.as_str()))
            .count()
            .await?,
        1
    );
    embeddings.assert_generated_times(2);

    Ok(())
}

#[laravel::test]
async fn installation_rejects_an_email_outside_the_primary_administrator_policy(app: Application) {
    let _disk = storage::fake("local").expect("local storage fake should be available");
    let embeddings = ai::fake_embeddings();

    app.post("/install")
        .from("/install")
        .form([
            ("email", "other@example.com"),
            ("email_confirmation", "other@example.com"),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            (
                "password_confirmation",
                "a-test-password-with-at-least-sixteen-characters",
            ),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    embeddings.assert_generated_times(1);
}

#[laravel::test]
async fn installation_store_failure_redirects_with_a_safe_retry_error(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let embeddings = ai::fake_embeddings();

    db::query!(
        r#"CREATE OR REPLACE FUNCTION test_reject_installation_admin()
        RETURNS trigger
        LANGUAGE plpgsql
        AS $$ BEGIN RAISE EXCEPTION 'sensitive database failure'; END; $$"#
    )
    .statement()
    .await?;
    db::query!(
        "CREATE TRIGGER test_reject_installation_admin BEFORE INSERT ON users FOR EACH ROW EXECUTE FUNCTION test_reject_installation_admin()"
    )
    .statement()
    .await?;

    app.post("/install")
        .from("/install")
        .form([
            ("email", PRIMARY_ADMIN_EMAIL),
            ("email_confirmation", PRIMARY_ADMIN_EMAIL),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            (
                "password_confirmation",
                "a-test-password-with-at-least-sixteen-characters",
            ),
        ])
        .await
        .assert_redirect_back_with_errors(&["installation"])
        .assert_invalid_messages(&[(
            "installation",
            "Installation could not be completed. Review the readiness checks and try again after the required services recover. Passwords were cleared; enter them again before retrying.",
        )]);

    assert_eq!(
        User::query()
            .filter(User::role.eq(UserRole::Administrator.as_str()))
            .count()
            .await?,
        0
    );
    embeddings.assert_generated_times(1);

    Ok(())
}

#[laravel::test]
async fn installation_rejects_invalid_email_and_weak_password(app: Application) {
    app.post("/install")
        .from("/install")
        .form([
            ("email", "not-an-email"),
            ("email_confirmation", "not-an-email"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email", "password"]);
}

#[laravel::test]
async fn installation_rejects_email_confirmation_mismatch_on_confirmation_field(app: Application) {
    let _disk = storage::fake("local").expect("local storage fake should be available");
    let embeddings = ai::fake_embeddings();

    app.post("/install")
        .from("/install")
        .form([
            ("email", PRIMARY_ADMIN_EMAIL),
            ("email_confirmation", "different@example.test"),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            (
                "password_confirmation",
                "a-test-password-with-at-least-sixteen-characters",
            ),
        ])
        .await
        .assert_redirect_back_with_errors(&["email_confirmation"])
        .assert_valid(&["email"])
        .assert_invalid_messages(&[("email_confirmation", "designated primary administrator email again")]);
    embeddings.assert_generated_times(1);
}

#[laravel::test]
async fn installation_rejects_password_confirmation_mismatch_on_confirmation_field(app: Application) {
    app.post("/install")
        .from("/install")
        .form([
            ("email", PRIMARY_ADMIN_EMAIL),
            ("email_confirmation", PRIMARY_ADMIN_EMAIL),
            ("password", "a-test-password-with-at-least-sixteen-characters"),
            ("password_confirmation", "a-different-password-with-sixteen-chars"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password_confirmation"])
        .assert_valid(&["email", "email_confirmation", "password"])
        .assert_invalid_messages(&[("password_confirmation", "password confirmation does not match")]);
}

#[laravel::test]
async fn installation_prompt_does_not_echo_submitted_email_or_password(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let embeddings = ai::fake_embeddings();
    let email_sentinel = "install-email-sentinel@example.test";
    let password_sentinel = "install-password-sentinel-with-16-chars";

    app.post("/install")
        .from("/install")
        .form([
            ("email", email_sentinel),
            ("email_confirmation", email_sentinel),
            ("password", password_sentinel),
            ("password_confirmation", password_sentinel),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "designated primary administrator")]);

    app.get("/install")
        .await
        .assert_ok()
        .assert_dont_see(email_sentinel)
        .assert_dont_see(password_sentinel)
        .assert_dont_see("DATABASE_URL")
        .assert_dont_see("MCP_ACCESS_TOKEN")
        .assert_dont_see("BEGIN PRIVATE KEY")
        .assert_dont_see("raw-log-sentinel");
    embeddings.assert_generated_times(2);

    Ok(())
}
