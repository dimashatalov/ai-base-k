use laravel::db;
use laravel::model::{create, update};
use laravel::time::{Dates, ToSpan};
use laravel::validation::invalid;

use crate::models::{
    Project, ProjectColumn, ProjectContextCard, ProjectContextLink, ProjectInvitation, ProjectMember, ProjectRole,
    ProjectTask, User,
};

const DEFAULT_COLUMNS: [&str; 4] = ["Project", "To Do", "In Process", "Done"];

pub async fn create_project(name: String, creator: &User) -> laravel::Result<Project> {
    db::transaction(async |_| {
        let project = create!(Project {
            name,
            created_by: creator.id,
        })
        .await?;

        create!(ProjectMember {
            project_id: project.id,
            user_id: creator.id,
            role: ProjectRole::Administrator.as_str(),
        })
        .await?;

        for (position, name) in DEFAULT_COLUMNS.iter().enumerate() {
            create!(ProjectColumn {
                project_id: project.id,
                name: *name,
                position: position as i32,
                is_builtin: true,
                is_archived: false,
            })
            .await?;
        }

        Ok(project)
    })
    .await
}

pub async fn require_member(project_id: i64, user_id: u64) -> laravel::Result<ProjectMember> {
    ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::user_id.eq(user_id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

pub async fn require_admin(project_id: i64, user_id: u64) -> laravel::Result<ProjectMember> {
    let member = require_member(project_id, user_id).await?;
    if member.role != ProjectRole::Administrator.as_str() {
        return Err(laravel::abort(403));
    }
    Ok(member)
}

pub async fn touch_project(project_id: i64) -> laravel::Result<()> {
    let mut project = Project::find_or_fail(project_id).await?;
    update!(project {
        updated_at: laravel::now().timestamp()
    })
    .await?;
    Ok(())
}

pub fn parse_context_links(value: &str) -> laravel::Result<Vec<String>> {
    let mut links = Vec::new();
    for line in value.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let Ok(url) = url::Url::parse(line) else {
            invalid!(links => "Enter one valid HTTP or HTTPS URL per line.");
        };
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || line.len() > 2048
        {
            invalid!(links => "Enter one valid HTTP or HTTPS URL per line.");
        }
        let normalized = url.to_string();
        if !links.contains(&normalized) {
            links.push(normalized);
        }
    }
    if links.len() > 20 {
        invalid!(links => "Add no more than 20 guidance links.");
    }
    Ok(links)
}

pub async fn create_context_card(
    project_id: i64,
    actor_id: u64,
    title: &str,
    body: &str,
    links: &[String],
) -> laravel::Result<ProjectContextCard> {
    db::transaction(async |_| {
        let card = create!(ProjectContextCard {
            project_id,
            title,
            body,
            created_by: actor_id,
            edited_by: actor_id,
            archived_at: None,
        })
        .await?;
        insert_context_links(card.id, links).await?;
        Ok(card)
    })
    .await
}

pub async fn update_context_card(
    card: &mut ProjectContextCard,
    actor_id: u64,
    title: &str,
    body: &str,
    links: &[String],
) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(card {
            title,
            body,
            edited_by: actor_id,
            updated_at: laravel::now().timestamp(),
        })
        .await?;
        let existing = ProjectContextLink::query()
            .filter(ProjectContextLink::context_card_id.eq(card.id))
            .get()
            .await?;
        for link in existing {
            link.delete().await?;
        }
        insert_context_links(card.id, links).await?;
        Ok(())
    })
    .await
}

async fn insert_context_links(card_id: i64, links: &[String]) -> laravel::Result<()> {
    for (position, url) in links.iter().enumerate() {
        create!(ProjectContextLink {
            context_card_id: card_id,
            url,
            position: position as i32,
        })
        .await?;
    }
    Ok(())
}

pub async fn validate_assignee(project_id: i64, assignee_id: Option<u64>) -> laravel::Result<()> {
    let Some(assignee_id) = assignee_id else { return Ok(()) };
    if ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::user_id.eq(assignee_id))
        .exists()
        .await?
    {
        return Ok(());
    }
    invalid!(assigned_to => "Choose an active member of this project.");
}

pub async fn invite_member(
    project_id: i64,
    actor_id: u64,
    email: String,
    role: ProjectRole,
) -> laravel::Result<ProjectInvitation> {
    let email = email.trim().to_lowercase();
    if let Some(user) = User::first_where(User::email.eq(&email)).await?
        && ProjectMember::query()
            .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::user_id.eq(user.id))
            .exists()
            .await?
    {
        invalid!(email => "This user is already a member of the project.");
    }

    let existing = ProjectInvitation::query()
        .filter(ProjectInvitation::project_id.eq(project_id) & ProjectInvitation::email.eq(&email))
        .get()
        .await?;
    if existing
        .iter()
        .any(|invite| invite.accepted_at.is_none() && invite.revoked_at.is_none() && !invite.expires_at.is_past())
    {
        invalid!(email => "A pending invitation already exists for this email.");
    }

    let now = laravel::now();
    let invite = create!(ProjectInvitation {
        project_id,
        email,
        role: role.as_str(),
        token: uuid::Uuid::new_v4().simple().to_string(),
        invited_by: actor_id,
        expires_at: now.plus(7.days()).timestamp(),
        accepted_at: None,
        revoked_at: None,
    })
    .await?;
    touch_project(project_id).await?;
    Ok(invite)
}

pub async fn accept_invitation(token: &str, user: &User) -> laravel::Result<i64> {
    db::transaction(async |_| {
        let mut invite = ProjectInvitation::first_where(ProjectInvitation::token.eq(token))
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        if invite.accepted_at.is_some() || invite.revoked_at.is_some() || invite.expires_at.is_past() {
            return Err(laravel::abort(404));
        }
        if invite.email != user.email.to_lowercase() {
            return Err(laravel::abort(403));
        }

        if !ProjectMember::query()
            .filter(ProjectMember::project_id.eq(invite.project_id) & ProjectMember::user_id.eq(user.id))
            .exists()
            .await?
        {
            create!(ProjectMember {
                project_id: invite.project_id,
                user_id: user.id,
                role: invite.role.clone(),
            })
            .await?;
        }
        update!(invite {
            accepted_at: laravel::now().timestamp()
        })
        .await?;
        touch_project(invite.project_id).await?;

        Ok(invite.project_id)
    })
    .await
}

pub async fn resend_invitation(project_id: i64, invitation_id: i64) -> laravel::Result<ProjectInvitation> {
    let mut invite = ProjectInvitation::query()
        .filter(ProjectInvitation::project_id.eq(project_id) & ProjectInvitation::id.eq(invitation_id))
        .first_or_fail()
        .await?;
    if invite.accepted_at.is_some() || invite.revoked_at.is_some() {
        invalid!(invite => "Only an unaccepted invitation can be resent.");
    }
    let now = laravel::now();
    update!(invite {
        token: uuid::Uuid::new_v4().simple().to_string(),
        expires_at: now.plus(7.days()).timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    Ok(invite)
}

pub async fn change_member_role(project_id: i64, member_id: i64, actor_id: u64, role: &str) -> laravel::Result<bool> {
    if ![ProjectRole::Administrator.as_str(), ProjectRole::Member.as_str()].contains(&role) {
        invalid!(role => "Choose Administrator or Member.");
    }

    db::transaction(async |_| {
        let administrators = ProjectMember::query()
            .filter(
                ProjectMember::project_id.eq(project_id) & ProjectMember::role.eq(ProjectRole::Administrator.as_str()),
            )
            .order_by(ProjectMember::id)
            .lock_for_update()
            .get()
            .await?;
        let mut member = ProjectMember::query()
            .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::id.eq(member_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if member.role == ProjectRole::Administrator.as_str()
            && role != ProjectRole::Administrator.as_str()
            && administrators.len() <= 1
        {
            invalid!(role => "Promote another project administrator before demoting the last one.");
        }
        let is_self_demoted = member.user_id == actor_id && role == ProjectRole::Member.as_str();
        update!(member { role }).await?;
        touch_project(project_id).await?;
        Ok(is_self_demoted)
    })
    .await
}

pub async fn remove_member(
    project_id: i64,
    member_id: i64,
    reassign_to: Option<u64>,
    actor_id: u64,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let administrators = ProjectMember::query()
            .filter(
                ProjectMember::project_id.eq(project_id) & ProjectMember::role.eq(ProjectRole::Administrator.as_str()),
            )
            .order_by(ProjectMember::id)
            .lock_for_update()
            .get()
            .await?;
        let member = ProjectMember::query()
            .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::id.eq(member_id))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if member.role == ProjectRole::Administrator.as_str() && administrators.len() <= 1 {
            invalid!(member => "Promote another project administrator before removing the last one.");
        }

        if let Some(reassign_to) = reassign_to
            && !ProjectMember::query()
                .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::user_id.eq(reassign_to))
                .exists()
                .await?
        {
            invalid!(reassign_to => "Choose another active project member for reassignment.");
        }

        let assigned = ProjectTask::query()
            .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::assigned_to.eq(member.user_id))
            .get()
            .await?;
        for mut task in assigned {
            update!(task {
                assigned_to: reassign_to,
                edited_by: actor_id,
                updated_at: laravel::now().timestamp(),
            })
            .await?;
        }
        member.delete().await?;
        touch_project(project_id).await?;
        Ok(())
    })
    .await
}
