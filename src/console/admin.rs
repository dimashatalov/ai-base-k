use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::{PRIMARY_ADMIN_EMAIL, User, UserRole};

/// Create an administrator account without storing a default password.
#[command("admin:create")]
pub async fn create_admin(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Administrator name").required(true).await?;
    let email = console
        .ask("Administrator email")
        .required(true)
        .validate(|email: &String| {
            if email.contains('@') {
                Ok(())
            } else {
                Err("Enter a valid email address.")
            }
        })
        .await?;
    let email = email.trim().to_lowercase();
    let password = console
        .password("Choose a password")
        .required(true)
        .validate(|password: &String| {
            if password.len() >= 16 {
                Ok(())
            } else {
                Err("Use at least 16 characters.")
            }
        })
        .await?;

    create!(User {
        name: &name,
        email: &email,
        role: UserRole::Administrator.as_str(),
        is_primary_admin: email == PRIMARY_ADMIN_EMAIL,
        email_verified_at: laravel::now(),
        password: &password,
    })
    .await?;

    console.success("Administrator account created.");

    Ok(())
}
