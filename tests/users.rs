use app::models::{PRIMARY_ADMIN_EMAIL, User, UserRole};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_and_non_administrators_cannot_manage_users(app: Application) -> laravel::Result<()> {
    app.get("/admin/users").await.assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/admin/users").acting_as(&user).await.assert_forbidden();
    app.post("/admin/users")
        .acting_as(&user)
        .form([("name", "Blocked user")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn administrators_can_create_search_and_update_users_without_exposing_hashes(
    app: Application,
) -> laravel::Result<()> {
    let administrator = primary_admin().await?;
    app.get("/admin/users/create")
        .acting_as(&administrator)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Form")
        .equals("mode", "create");

    let response = app
        .post("/admin/users")
        .acting_as(&administrator)
        .from("/admin/users/create")
        .form([
            ("name", "New Workspace User"),
            ("email", "NEW.USER@EXAMPLE.COM"),
            ("role", "user"),
            ("password", "a-new-test-password-with-32-characters"),
            ("password_confirmation", "a-new-test-password-with-32-characters"),
        ])
        .await;
    response.assert_redirect_to("/admin/users");

    let mut created = User::first_where(User::email.eq("new.user@example.com"))
        .await?
        .expect("new user should exist with normalized email");
    assert_eq!(created.role, UserRole::User.as_str());
    assert!(!created.is_primary_admin);

    app.get(format!("/admin/users/{}/edit", created.id))
        .acting_as(&administrator)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Form")
        .equals("record.email", "new.user@example.com")
        .missing("record.password")
        .missing("record.remember_token");

    app.get("/admin/users?q=workspace")
        .acting_as(&administrator)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .equals("filters.q", "workspace")
        .has_count("users", 1)
        .equals("users.0.email", "new.user@example.com")
        .equals("users.0.role", "user")
        .missing("users.0.password");

    app.put(format!("/admin/users/{}", created.id))
        .acting_as(&administrator)
        .from("/admin/users")
        .form([
            ("name", "Updated Workspace User"),
            ("email", "New.User@Example.com"),
            ("role", "administrator"),
        ])
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", created.id));

    created.refresh().await?;
    assert_eq!(created.name, "Updated Workspace User");
    assert_eq!(created.email, "new.user@example.com");
    assert_eq!(created.role, UserRole::Administrator.as_str());

    app.put(format!("/admin/users/{}/password", created.id))
        .acting_as(&administrator)
        .from("/admin/users")
        .form([
            ("password", "updated-test-password-with-32-characters"),
            ("password_confirmation", "updated-test-password-with-32-characters"),
        ])
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", created.id));

    let response = app
        .post("/login")
        .form([
            ("email", "new.user@example.com"),
            ("password", "updated-test-password-with-32-characters"),
        ])
        .await;
    response.assert_redirect_to("/admin").assert_authenticated_as(&created);

    app.delete(format!("/admin/users/{}", created.id))
        .acting_as(&administrator)
        .from("/admin/users")
        .await
        .assert_redirect_to("/admin/users");
    assert!(User::find_or_fail(created.id).await.is_err());

    Ok(())
}

#[laravel::test]
async fn user_emails_are_case_insensitive_and_primary_admin_status_stays_with_its_account(
    app: Application,
) -> laravel::Result<()> {
    let administrator = primary_admin().await?;
    let existing = create!(User::factory() {
        name: "Existing User",
        email: "same@example.com",
    })
    .await?;

    app.post("/admin/users")
        .acting_as(&administrator)
        .from("/admin/users/create")
        .form([
            ("name", "Duplicate User"),
            ("email", "SAME@EXAMPLE.COM"),
            ("role", "user"),
            ("password", "a-new-test-password-with-32-characters"),
            ("password_confirmation", "a-new-test-password-with-32-characters"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.put(format!("/admin/users/{}", administrator.id))
        .acting_as(&administrator)
        .from("/admin/users")
        .form([
            ("name", administrator.name.as_str()),
            ("email", "primary.changed@example.com"),
            ("role", "administrator"),
        ])
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", administrator.id));

    let primary = User::find_or_fail(administrator.id).await?;
    assert!(primary.is_primary_admin);
    assert_eq!(primary.email, "primary.changed@example.com");

    app.post("/admin/users")
        .acting_as(&primary)
        .from("/admin/users/create")
        .form([
            ("name", "Attempted Replacement"),
            ("email", PRIMARY_ADMIN_EMAIL),
            ("role", "administrator"),
            ("password", "a-new-test-password-with-32-characters"),
            ("password_confirmation", "a-new-test-password-with-32-characters"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    assert!(User::find_or_fail(existing.id).await.is_ok());
    Ok(())
}

#[laravel::test]
async fn primary_and_last_administrator_cannot_be_demoted_or_deleted(app: Application) -> laravel::Result<()> {
    let primary = primary_admin().await?;
    let primary_demotion = app
        .put(format!("/admin/users/{}", primary.id))
        .acting_as(&primary)
        .from("/admin/users")
        .form([
            ("name", primary.name.as_str()),
            ("email", primary.email.as_str()),
            ("role", "user"),
        ])
        .await;
    primary_demotion.assert_redirect_back_with_errors(&["role"]);

    app.delete(format!("/admin/users/{}", primary.id))
        .acting_as(&primary)
        .from("/admin/users")
        .await
        .assert_redirect_back_with_errors(&["user"]);
    assert!(User::find_or_fail(primary.id).await.is_ok());

    let solo_admin = create!(User::factory() {
        email: "solo-admin@example.com",
        role: UserRole::Administrator.as_str(),
        is_primary_admin: false,
    })
    .await?;
    let mut primary = primary;
    update!(primary {
        role: UserRole::User.as_str(),
        is_primary_admin: false
    })
    .await?;

    app.delete(format!("/admin/users/{}", solo_admin.id))
        .acting_as(&solo_admin)
        .from("/admin/users")
        .await
        .assert_redirect_back_with_errors(&["user"]);

    app.put(format!("/admin/users/{}", solo_admin.id))
        .acting_as(&solo_admin)
        .from("/admin/users")
        .form([
            ("name", solo_admin.name.as_str()),
            ("email", solo_admin.email.as_str()),
            ("role", "user"),
        ])
        .await
        .assert_redirect_back_with_errors(&["role"]);

    Ok(())
}

#[laravel::test]
async fn users_referenced_by_project_data_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let administrator = primary_admin().await?;
    let project_owner = User::factory().create().await?;
    app.post("/admin/projects")
        .acting_as(&project_owner)
        .from("/admin/projects/create")
        .form([("name", "Owned project")])
        .await
        .assert_redirect();

    app.delete(format!("/admin/users/{}", project_owner.id))
        .acting_as(&administrator)
        .from("/admin/users")
        .await
        .assert_redirect_back_with_errors(&["user"]);
    assert!(User::find_or_fail(project_owner.id).await.is_ok());

    Ok(())
}

async fn primary_admin() -> laravel::Result<User> {
    create!(User::factory() {
        name: "Primary Administrator",
        email: PRIMARY_ADMIN_EMAIL,
        role: UserRole::Administrator.as_str(),
        is_primary_admin: true,
        password: "test-password-with-at-least-sixteen-characters",
    })
    .await
}
