use laravel::db;
use laravel::model::{create, update};
use laravel::validation::invalid;

use crate::models::{
    PRIMARY_ADMIN_EMAIL, Project, ProjectContextCard, ProjectInvitation, ProjectMember, ProjectTask,
    ProjectTaskAttachment, ProjectTaskComment, User, UserRole,
};

pub async fn create_user(
    name: String,
    email: String,
    role: UserRole,
    password: laravel::hash::Password,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let administrators = lock_administrators().await?;
        let is_primary = email == PRIMARY_ADMIN_EMAIL;

        if is_primary && role != UserRole::Administrator {
            invalid!(role => "The primary administrator must have the Administrator role.");
        }
        if is_primary && administrators.iter().any(|user| user.is_primary_admin) {
            invalid!(email => "The primary administrator already exists and cannot be transferred through this form.");
        }

        create!(User {
            name,
            email,
            role: role.as_str(),
            is_primary_admin: is_primary,
            email_verified_at: None,
            password: &password,
        })
        .await?;

        Ok(())
    })
    .await
}

pub async fn update_user(user_id: u64, name: String, email: String, role: UserRole) -> laravel::Result<()> {
    db::transaction(async |_| {
        let administrators = lock_administrators().await?;
        let mut user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if user.is_primary_admin && role != UserRole::Administrator {
            invalid!(role => "The primary administrator cannot be demoted.");
        }
        if user.is_administrator()
            && role != UserRole::Administrator
            && administrators.len() <= 1
        {
            invalid!(role => "Promote another user to Administrator before demoting the last administrator.");
        }

        let is_primary = user.is_primary_admin || email == PRIMARY_ADMIN_EMAIL;
        if email == PRIMARY_ADMIN_EMAIL && !user.is_primary_admin {
            if role != UserRole::Administrator {
                invalid!(role => "The primary administrator must have the Administrator role.");
            }
            if administrators.iter().any(|administrator| administrator.is_primary_admin) {
                invalid!(email => "The primary administrator already exists and cannot be transferred through this form.");
            }
        }

        update!(user {
            name,
            email,
            role: role.as_str(),
            is_primary_admin: is_primary,
        })
        .await?;

        Ok(())
    })
    .await
}

pub async fn update_password(user_id: u64, password: laravel::hash::Password) -> laravel::Result<()> {
    let mut user = User::find_or_fail(user_id).await?;
    update!(user { password: &password }).await?;
    Ok(())
}

pub async fn delete_user(user_id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        let administrators = lock_administrators().await?;
        let user = User::query()
            .filter(User::id.eq(user_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if user.is_primary_admin {
            invalid!(user => "The primary administrator cannot be deleted.");
        }
        if user.is_administrator() && administrators.len() <= 1 {
            invalid!(user => "Promote another user to Administrator before deleting the last administrator.");
        }
        if project_data_exists(user_id).await? {
            invalid!(user => "Remove this user from project access and content before deleting the workspace account.");
        }

        user.delete().await?;
        Ok(())
    })
    .await
}

async fn project_data_exists(user_id: u64) -> laravel::Result<bool> {
    Ok(Project::query()
        .filter(Project::created_by.eq(user_id))
        .exists()
        .await?
        || ProjectMember::query()
            .filter(ProjectMember::user_id.eq(user_id))
            .exists()
            .await?
        || ProjectInvitation::query()
            .filter(ProjectInvitation::invited_by.eq(user_id))
            .exists()
            .await?
        || ProjectContextCard::query()
            .filter(ProjectContextCard::created_by.eq(user_id) | ProjectContextCard::edited_by.eq(user_id))
            .exists()
            .await?
        || ProjectTask::query()
            .filter(
                ProjectTask::created_by.eq(user_id)
                    | ProjectTask::edited_by.eq(user_id)
                    | ProjectTask::assigned_to.eq(user_id),
            )
            .exists()
            .await?
        || ProjectTaskComment::query()
            .filter(ProjectTaskComment::author_id.eq(user_id))
            .exists()
            .await?
        || ProjectTaskAttachment::query()
            .filter(ProjectTaskAttachment::uploaded_by.eq(user_id))
            .exists()
            .await?)
}

async fn lock_administrators() -> laravel::Result<Vec<User>> {
    User::query()
        .filter(User::role.eq(UserRole::Administrator.as_str()))
        .order_by(User::id)
        .lock_for_update()
        .get()
        .await
}
