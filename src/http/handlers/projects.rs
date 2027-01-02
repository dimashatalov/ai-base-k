use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::project_attachments;
use crate::actions::projects as project_actions;
use crate::models::{
    Project, ProjectColumn, ProjectContextAttachment, ProjectContextCard, ProjectContextLink, ProjectInvitation,
    ProjectMember, ProjectRole, ProjectTask, ProjectTaskAttachment, ProjectTaskComment, TaskPriority, User,
};

#[derive(Serialize)]
struct ProjectSummary {
    id: i64,
    name: String,
    role: String,
    member_count: u64,
    updated_at: Timestamp,
}

#[derive(Serialize)]
struct MemberSummary {
    id: i64,
    user_id: u64,
    name: String,
    email: String,
    role: String,
}

#[derive(Serialize)]
struct InvitationSummary {
    id: i64,
    email: String,
    role: String,
    status: String,
    invite_path: Option<String>,
    expires_at: Timestamp,
}

#[derive(Serialize)]
struct ContextCardSummary {
    id: i64,
    title: String,
    body: String,
    links: Vec<String>,
    attachments: Vec<ContextAttachmentSummary>,
    author: String,
    editor: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Serialize)]
struct ContextAttachmentSummary {
    id: i64,
    original_name: String,
    content_type: String,
    size_bytes: i64,
    download_path: String,
    thumbnail_path: Option<String>,
}

#[derive(Serialize)]
struct TaskSummary {
    id: i64,
    column_id: i64,
    title: String,
    description: String,
    created_by: u64,
    creator: String,
    assigned_to: Option<u64>,
    assignee: Option<String>,
    edited_by: u64,
    editor: String,
    priority: String,
    image_preview_path: Option<String>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Serialize)]
struct CommentSummary {
    id: i64,
    author_id: u64,
    author: String,
    body: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Serialize)]
struct AttachmentSummary {
    id: i64,
    original_name: String,
    content_type: String,
    size_bytes: i64,
    download_path: String,
    thumbnail_path: Option<String>,
}

#[derive(Serialize)]
struct ProjectFilters {
    q: String,
}

#[laravel::query]
pub struct ProjectQuery {
    #[default]
    q: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProjectInput {
    #[validate(required, max_length(160))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ContextInput {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(required, max_length(20000))]
    body: String,
    #[validate(max_length(20000))]
    links: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TaskInput {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(required, max_length(20000))]
    description: String,
    priority: String,
    assigned_to: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MoveTaskInput {
    column_id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommentInput {
    #[validate(required, max_length(10000))]
    body: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct InviteInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RoleInput {
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RemoveMemberInput {
    reassign_to: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ColumnInput {
    #[validate(required, max_length(120))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ColumnPositionInput {
    position: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AttachmentInput {
    #[validate(required, file, max_kilobytes(10240))]
    file: UploadedFile,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<ProjectQuery>,
) -> laravel::Result<Page> {
    let search = filters.q.trim();
    let memberships = ProjectMember::query()
        .filter(ProjectMember::user_id.eq(actor.id))
        .get()
        .await?;
    let mut projects = Vec::new();
    for member in memberships {
        let Some(project) = Project::find(member.project_id).await? else {
            continue;
        };
        if !search.is_empty() && !project.name.to_lowercase().contains(&search.to_lowercase()) {
            continue;
        }
        let member_count = ProjectMember::query()
            .filter(ProjectMember::project_id.eq(project.id))
            .count()
            .await?;
        projects.push(ProjectSummary {
            id: project.id,
            name: project.name,
            role: member.role,
            member_count,
            updated_at: project.updated_at,
        });
    }
    projects.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));

    Ok(inertia::render(
        "Projects/Index",
        props! {
            "user" => &actor.name,
            "projects" => projects,
            "filters" => ProjectFilters { q: search.to_owned() },
        },
    ))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> Page {
    inertia::render("Projects/Form", props! { "user" => &actor.name })
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ProjectInput>,
) -> laravel::Result<Redirect> {
    let name = input.name.trim().to_owned();
    if name.is_empty() {
        invalid!(name => "Enter a project name.");
    }
    let project = project_actions::create_project(name, &actor).await?;
    Ok(Redirect::to(format!("/admin/projects/{}", project.id)))
}

pub async fn show(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<ProjectQuery>,
) -> laravel::Result<Page> {
    let member = project_actions::require_member(project_id, actor.id).await?;
    let project = Project::find_or_fail(project_id).await?;
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::is_archived.eq(false))
        .order_by(ProjectColumn::position)
        .order_by(ProjectColumn::id)
        .get()
        .await?;
    let context_cards = ProjectContextCard::query()
        .filter(ProjectContextCard::project_id.eq(project_id) & ProjectContextCard::archived_at.is_null())
        .order_by(ProjectContextCard::updated_at.desc())
        .get()
        .await?;
    let mut context_links = HashMap::new();
    let mut context_attachments = HashMap::new();
    for card in &context_cards {
        let links = ProjectContextLink::query()
            .filter(ProjectContextLink::context_card_id.eq(card.id))
            .order_by(ProjectContextLink::position)
            .get()
            .await?
            .into_iter()
            .map(|link| link.url)
            .collect::<Vec<_>>();
        context_links.insert(card.id, links);
        let attachments = ProjectContextAttachment::query()
            .filter(ProjectContextAttachment::context_card_id.eq(card.id))
            .order_by(ProjectContextAttachment::created_at)
            .get()
            .await?
            .into_iter()
            .map(|file| context_attachment_summary(file, project_id))
            .collect::<Vec<_>>();
        context_attachments.insert(card.id, attachments);
    }
    let member_rows = ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id))
        .get()
        .await?;
    let mut users = HashMap::new();
    for row in &member_rows {
        if let Some(user) = User::find(row.user_id).await? {
            users.insert(user.id, user);
        }
    }
    let search = filters.q.trim().to_lowercase();
    let task_rows = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id))
        .order_by(ProjectTask::updated_at.desc())
        .get()
        .await?;
    for user_id in context_cards
        .iter()
        .flat_map(|card| [card.created_by, card.edited_by])
        .chain(task_rows.iter().flat_map(|task| {
            [Some(task.created_by), Some(task.edited_by), task.assigned_to]
                .into_iter()
                .flatten()
        }))
    {
        if !users.contains_key(&user_id)
            && let Some(user) = User::find(user_id).await?
        {
            users.insert(user.id, user);
        }
    }
    let mut tasks = Vec::new();
    for task in task_rows {
        if !search.is_empty()
            && !task.title.to_lowercase().contains(&search)
            && !task.description.to_lowercase().contains(&search)
        {
            continue;
        }
        let task_id = task.id;
        let image = ProjectTaskAttachment::query()
            .filter(ProjectTaskAttachment::task_id.eq(task_id) & ProjectTaskAttachment::thumbnail_path.is_not_null())
            .order_by(ProjectTaskAttachment::created_at)
            .first()
            .await?;
        let mut summary = task_summary(task, &users);
        summary.image_preview_path = image.map(|file| {
            format!(
                "/admin/projects/{project_id}/tasks/{task_id}/attachments/{}/preview",
                file.id
            )
        });
        tasks.push(summary);
    }
    let contexts = context_cards
        .into_iter()
        .map(|card| {
            let links = context_links.remove(&card.id).unwrap_or_default();
            let attachments = context_attachments.remove(&card.id).unwrap_or_default();
            context_summary(card, &users, links, attachments)
        })
        .collect::<Vec<_>>();
    let members = member_rows
        .into_iter()
        .filter_map(|row| users.get(&row.user_id).map(|user| member_summary(row, user)))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Projects/Board",
        props! {
            "user" => &actor.name,
            "project" => project,
            "is_admin" => member.role == ProjectRole::Administrator.as_str(),
            "columns" => columns,
            "context_cards" => contexts,
            "tasks" => tasks,
            "members" => members,
            "filters" => ProjectFilters { q: filters.q.trim().to_owned() },
        },
    ))
}

pub async fn settings(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Page> {
    project_actions::require_admin(project_id, actor.id).await?;
    let project = Project::find_or_fail(project_id).await?;
    let member_rows = ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id))
        .order_by(ProjectMember::id)
        .get()
        .await?;
    let mut users = HashMap::new();
    for row in &member_rows {
        if let Some(user) = User::find(row.user_id).await? {
            users.insert(user.id, user);
        }
    }
    let members = member_rows
        .into_iter()
        .filter_map(|row| users.get(&row.user_id).map(|user| member_summary(row, user)))
        .collect::<Vec<_>>();
    let invites = ProjectInvitation::query()
        .filter(ProjectInvitation::project_id.eq(project_id))
        .order_by(ProjectInvitation::updated_at.desc())
        .get()
        .await?
        .into_iter()
        .map(invitation_summary)
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Projects/Settings",
        props! {
            "user" => &actor.name,
            "project" => project,
            "members" => members,
            "invitations" => invites,
        },
    ))
}

pub async fn invite(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<InviteInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let role = match input.role.as_str() {
        "administrator" => ProjectRole::Administrator,
        "member" => ProjectRole::Member,
        _ => invalid!(role => "Choose Administrator or Member."),
    };
    project_actions::invite_member(project_id, actor.id, input.email, role).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/settings")))
}

pub async fn accept_invitation(
    Params(token): Params<String>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let project_id = project_actions::accept_invitation(&token, &actor).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn show_invitation(
    Params(token): Params<String>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Page> {
    let invite = ProjectInvitation::first_where(ProjectInvitation::token.eq(&token))
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if invite.email != actor.email.to_lowercase()
        || invite.revoked_at.is_some()
        || invite.accepted_at.is_some()
        || invite.expires_at.is_past()
    {
        return Err(laravel::abort(404));
    }
    let project = Project::find_or_fail(invite.project_id).await?;
    Ok(inertia::render(
        "Projects/AcceptInvitation",
        props! {
            "user" => &actor.name,
            "project_name" => project.name,
            "email" => invite.email,
            "token" => token,
        },
    ))
}

pub async fn resend_invitation(
    Params((project_id, invitation_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    project_actions::resend_invitation(project_id, invitation_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/settings")))
}

pub async fn change_member_role(
    Params((project_id, member_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RoleInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let is_self_demoted = project_actions::change_member_role(project_id, member_id, actor.id, &input.role).await?;
    if is_self_demoted {
        return Ok(Redirect::to(format!("/admin/projects/{project_id}")).with(
            "status",
            "Your project role is now Member. You still have access to this project.",
        ));
    }
    Ok(Redirect::to(format!("/admin/projects/{project_id}/settings")))
}

pub async fn remove_member(
    Params((project_id, member_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<RemoveMemberInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    project_actions::remove_member(project_id, member_id, input.reassign_to, actor.id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/settings")))
}

pub async fn revoke_invitation(
    Params((project_id, invitation_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut invite = ProjectInvitation::query()
        .filter(ProjectInvitation::project_id.eq(project_id) & ProjectInvitation::id.eq(invitation_id))
        .first_or_fail()
        .await?;
    if invite.accepted_at.is_none() && invite.revoked_at.is_none() {
        update!(invite {
            revoked_at: laravel::now().timestamp()
        })
        .await?;
        project_actions::touch_project(project_id).await?;
    }
    Ok(Redirect::to(format!("/admin/projects/{project_id}/settings")))
}

pub async fn store_context(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ContextInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let links = project_actions::parse_context_links(input.links.as_deref().unwrap_or_default())?;
    project_actions::create_context_card(project_id, actor.id, input.title.trim(), input.body.trim(), &links).await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn update_context(
    Params((project_id, card_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ContextInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut card = ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first_or_fail()
        .await?;
    let links = project_actions::parse_context_links(input.links.as_deref().unwrap_or_default())?;
    project_actions::update_context_card(&mut card, actor.id, input.title.trim(), input.body.trim(), &links).await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn archive_context(
    Params((project_id, card_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut card = ProjectContextCard::query()
        .filter(ProjectContextCard::project_id.eq(project_id) & ProjectContextCard::id.eq(card_id))
        .first_or_fail()
        .await?;
    update!(card {
        archived_at: Some(laravel::now().timestamp()),
        edited_by: actor.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn store_context_attachment(
    Params((project_id, card_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<AttachmentInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut card = ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first_or_fail()
        .await?;
    let owner_path = format!("context/{card_id}");
    let stored = project_attachments::store_upload(&input.file, project_id, &owner_path).await?;
    if let Err(error) = create!(ProjectContextAttachment {
        context_card_id: card_id,
        uploaded_by: actor.id,
        original_name: stored.original_name,
        storage_path: stored.storage_path.clone(),
        thumbnail_path: stored.thumbnail_path.clone(),
        content_type: stored.content_type,
        size_bytes: stored.size_bytes,
    })
    .await
    {
        project_attachments::delete_files(&stored.storage_path, stored.thumbnail_path.as_deref()).await;
        return Err(error);
    }
    update!(card {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn destroy_context_attachment(
    Params((project_id, card_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut card = ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first_or_fail()
        .await?;
    let file = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(card_id) & ProjectContextAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    let storage_path = file.storage_path.clone();
    let thumbnail_path = file.thumbnail_path.clone();
    file.delete().await?;
    project_attachments::delete_files(&storage_path, thumbnail_path.as_deref()).await;
    update!(card {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn context_attachment(
    Params((project_id, card_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<storage::FileResponse> {
    project_actions::require_member(project_id, actor.id).await?;
    ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first_or_fail()
        .await?;
    let file = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(card_id) & ProjectContextAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    storage::disk("local")?.response(&file.storage_path)
}

pub async fn context_attachment_preview(
    Params((project_id, card_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<storage::FileResponse> {
    project_actions::require_member(project_id, actor.id).await?;
    ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first_or_fail()
        .await?;
    let file = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(card_id) & ProjectContextAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    let Some(path) = file.thumbnail_path else {
        return Err(laravel::abort(404));
    };
    storage::disk("local")?.response(&path)
}

pub async fn store_column(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ColumnInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let name = input.name.trim().to_owned();
    validate_column_name(project_id, &name, None).await?;
    let position = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id))
        .count()
        .await? as i32;
    create!(ProjectColumn {
        project_id,
        name,
        position,
        is_builtin: false,
        is_archived: false,
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn update_column(
    Params((project_id, column_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ColumnInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut column = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::id.eq(column_id))
        .first_or_fail()
        .await?;
    if column.is_builtin {
        invalid!(name => "Default columns cannot be renamed.");
    }
    let name = input.name.trim().to_owned();
    validate_column_name(project_id, &name, Some(column_id)).await?;
    update!(column { name }).await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

async fn validate_column_name(project_id: i64, name: &str, current_column_id: Option<i64>) -> laravel::Result<()> {
    if name.is_empty() {
        invalid!(name => "Enter a column name.");
    }
    if ["Project", "To Do", "In Process", "Done"]
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(name))
    {
        invalid!(name => "Choose a name that is not used by a default board column.");
    }
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id))
        .get()
        .await?;
    if columns
        .iter()
        .any(|column| Some(column.id) != current_column_id && column.name.eq_ignore_ascii_case(name))
    {
        invalid!(name => "A column with this name already exists.");
    }
    Ok(())
}

pub async fn move_column(
    Params((project_id, column_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<ColumnPositionInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let column = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::id.eq(column_id))
        .first_or_fail()
        .await?;
    if column.is_builtin || input.position < 4 {
        invalid!(position => "Default columns stay in their original order.");
    }
    let mut custom_columns = ProjectColumn::query()
        .filter(
            ProjectColumn::project_id.eq(project_id)
                & ProjectColumn::is_builtin.eq(false)
                & ProjectColumn::is_archived.eq(false),
        )
        .order_by(ProjectColumn::position)
        .order_by(ProjectColumn::id)
        .get()
        .await?;
    let Some(from_index) = custom_columns.iter().position(|item| item.id == column_id) else {
        return Err(laravel::abort(404));
    };
    let column = custom_columns.remove(from_index);
    let to_index = (input.position - 4).clamp(0, custom_columns.len() as i32) as usize;
    custom_columns.insert(to_index, column);
    for (index, mut item) in custom_columns.into_iter().enumerate() {
        update!(item {
            position: 4 + index as i32
        })
        .await?;
    }
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn archive_column(
    Params((project_id, column_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_admin(project_id, actor.id).await?;
    let mut column = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::id.eq(column_id))
        .first_or_fail()
        .await?;
    if column.is_builtin {
        invalid!(column => "Default columns cannot be archived.");
    }
    let todo = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::name.eq("To Do"))
        .first_or_fail()
        .await?;
    let tasks = ProjectTask::query()
        .filter(ProjectTask::column_id.eq(column_id))
        .get()
        .await?;
    for mut task in tasks {
        update!(task {
            column_id: todo.id,
            edited_by: actor.id,
            updated_at: laravel::now().timestamp(),
        })
        .await?;
    }
    update!(column { is_archived: true }).await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn store_task(
    Params(project_id): Params<i64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    project_actions::validate_assignee(project_id, input.assigned_to).await?;
    let Some(priority) = TaskPriority::parse(&input.priority) else {
        invalid!(priority => "Choose Low, Medium, Top, or Urgent.");
    };
    let column = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::name.eq("To Do"))
        .first_or_fail()
        .await?;
    create!(ProjectTask {
        project_id,
        column_id: column.id,
        title: input.title.trim(),
        description: input.description.trim(),
        created_by: actor.id,
        assigned_to: input.assigned_to,
        edited_by: actor.id,
        priority: priority.as_str(),
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn show_task(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Page> {
    project_actions::require_member(project_id, actor.id).await?;
    let task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let comments = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task_id))
        .order_by(ProjectTaskComment::created_at)
        .get()
        .await?;
    let attachments = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id))
        .order_by(ProjectTaskAttachment::created_at)
        .get()
        .await?
        .into_iter()
        .map(|file| attachment_summary(file, project_id))
        .collect::<Vec<_>>();
    let member_rows = ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id))
        .get()
        .await?;
    let mut users = HashMap::new();
    for row in member_rows {
        if let Some(user) = User::find(row.user_id).await? {
            users.insert(user.id, user);
        }
    }
    for user_id in [Some(task.created_by), Some(task.edited_by), task.assigned_to]
        .into_iter()
        .flatten()
        .chain(comments.iter().map(|comment| comment.author_id))
    {
        if !users.contains_key(&user_id)
            && let Some(user) = User::find(user_id).await?
        {
            users.insert(user.id, user);
        }
    }
    let comments = comments
        .into_iter()
        .map(|comment| CommentSummary {
            id: comment.id,
            author_id: comment.author_id,
            author: users
                .get(&comment.author_id)
                .map(|user| user.name.clone())
                .unwrap_or_default(),
            body: comment.body,
            created_at: comment.created_at,
            updated_at: comment.updated_at,
        })
        .collect::<Vec<_>>();
    let task = task_summary(task, &users);
    let project = Project::find_or_fail(project_id).await?;
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::is_archived.eq(false))
        .order_by(ProjectColumn::position)
        .get()
        .await?;

    Ok(inertia::render(
        "Projects/Task",
        props! {
            "user" => &actor.name,
            "project" => project,
            "task" => task,
            "columns" => columns,
            "comments" => comments,
            "attachments" => attachments,
            "current_user_id" => actor.id,
        },
    ))
}

pub async fn update_task(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    project_actions::validate_assignee(project_id, input.assigned_to).await?;
    let Some(priority) = TaskPriority::parse(&input.priority) else {
        invalid!(priority => "Choose Low, Medium, Top, or Urgent.");
    };
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    update!(task {
        title: input.title.trim(),
        description: input.description.trim(),
        assigned_to: input.assigned_to,
        priority: priority.as_str(),
        edited_by: actor.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn move_task(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<MoveTaskInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    let column = ProjectColumn::query()
        .filter(
            ProjectColumn::project_id.eq(project_id)
                & ProjectColumn::id.eq(input.column_id)
                & ProjectColumn::is_archived.eq(false),
        )
        .first_or_fail()
        .await?;
    if column.name == "Project" {
        invalid!(column_id => "Tasks cannot be moved into the Project guidance column.");
    }
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    update!(task {
        column_id: column.id,
        edited_by: actor.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn destroy_task(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    let attachments = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id))
        .get()
        .await?;
    ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?
        .delete()
        .await?;
    for file in attachments {
        project_attachments::delete_files(&file.storage_path, file.thumbnail_path.as_deref()).await;
    }
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}")))
}

pub async fn store_comment(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    create!(ProjectTaskComment {
        task_id,
        author_id: actor.id,
        body: input.body.trim(),
    })
    .await?;
    update!(task {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn update_comment(
    Params((project_id, task_id, comment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    let member = project_actions::require_member(project_id, actor.id).await?;
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let mut comment = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task_id) & ProjectTaskComment::id.eq(comment_id))
        .first_or_fail()
        .await?;
    if comment.author_id != actor.id && member.role != ProjectRole::Administrator.as_str() {
        return Err(laravel::abort(403));
    }
    update!(comment {
        body: input.body.trim()
    })
    .await?;
    update!(task {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn destroy_comment(
    Params((project_id, task_id, comment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let member = project_actions::require_member(project_id, actor.id).await?;
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let comment = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task_id) & ProjectTaskComment::id.eq(comment_id))
        .first_or_fail()
        .await?;
    if comment.author_id != actor.id && member.role != ProjectRole::Administrator.as_str() {
        return Err(laravel::abort(403));
    }
    comment.delete().await?;
    update!(task {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn store_attachment(
    Params((project_id, task_id)): Params<(i64, i64)>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<AttachmentInput>,
) -> laravel::Result<Redirect> {
    project_actions::require_member(project_id, actor.id).await?;
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let owner_path = format!("tasks/{task_id}");
    let stored = project_attachments::store_upload(&input.file, project_id, &owner_path).await?;
    if let Err(error) = create!(ProjectTaskAttachment {
        task_id,
        uploaded_by: actor.id,
        original_name: stored.original_name,
        storage_path: stored.storage_path.clone(),
        thumbnail_path: stored.thumbnail_path.clone(),
        content_type: stored.content_type,
        size_bytes: stored.size_bytes,
    })
    .await
    {
        project_attachments::delete_files(&stored.storage_path, stored.thumbnail_path.as_deref()).await;
        return Err(error);
    }
    update!(task {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn destroy_attachment(
    Params((project_id, task_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    let member = project_actions::require_member(project_id, actor.id).await?;
    ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let file = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id) & ProjectTaskAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    if file.uploaded_by != actor.id && member.role != ProjectRole::Administrator.as_str() {
        return Err(laravel::abort(403));
    }
    let mut task = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let storage_path = file.storage_path.clone();
    let thumbnail_path = file.thumbnail_path.clone();
    file.delete().await?;
    project_attachments::delete_files(&storage_path, thumbnail_path.as_deref()).await;
    update!(task {
        edited_by: actor.id,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    project_actions::touch_project(project_id).await?;
    Ok(Redirect::to(format!("/admin/projects/{project_id}/tasks/{task_id}")))
}

pub async fn attachment(
    Params((project_id, task_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<storage::FileResponse> {
    project_actions::require_member(project_id, actor.id).await?;
    let file = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id) & ProjectTaskAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    storage::disk("local")?.response(&file.storage_path)
}

pub async fn attachment_preview(
    Params((project_id, task_id, attachment_id)): Params<(i64, i64, i64)>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<storage::FileResponse> {
    project_actions::require_member(project_id, actor.id).await?;
    let file = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id) & ProjectTaskAttachment::id.eq(attachment_id))
        .first_or_fail()
        .await?;
    ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first_or_fail()
        .await?;
    let Some(path) = file.thumbnail_path else {
        return Err(laravel::abort(404));
    };
    storage::disk("local")?.response(&path)
}

fn member_summary(member: ProjectMember, user: &User) -> MemberSummary {
    MemberSummary {
        id: member.id,
        user_id: member.user_id,
        name: user.name.clone(),
        email: user.email.clone(),
        role: member.role,
    }
}

fn invitation_summary(invite: ProjectInvitation) -> InvitationSummary {
    let status = if invite.accepted_at.is_some() {
        "accepted"
    } else if invite.revoked_at.is_some() {
        "revoked"
    } else if invite.expires_at.is_past() {
        "expired"
    } else {
        "pending"
    };
    InvitationSummary {
        id: invite.id,
        email: invite.email,
        role: invite.role,
        status: status.to_owned(),
        invite_path: (status == "pending").then(|| format!("/project-invitations/{}", invite.token)),
        expires_at: invite.expires_at,
    }
}

fn context_summary(
    card: ProjectContextCard,
    users: &HashMap<u64, User>,
    links: Vec<String>,
    attachments: Vec<ContextAttachmentSummary>,
) -> ContextCardSummary {
    ContextCardSummary {
        id: card.id,
        title: card.title,
        body: card.body,
        links,
        attachments,
        author: users
            .get(&card.created_by)
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        editor: users
            .get(&card.edited_by)
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        created_at: card.created_at,
        updated_at: card.updated_at,
    }
}

fn context_attachment_summary(file: ProjectContextAttachment, project_id: i64) -> ContextAttachmentSummary {
    ContextAttachmentSummary {
        id: file.id,
        original_name: file.original_name,
        content_type: file.content_type,
        size_bytes: file.size_bytes,
        download_path: format!(
            "/admin/projects/{project_id}/context/{}/attachments/{}",
            file.context_card_id, file.id
        ),
        thumbnail_path: file.thumbnail_path.map(|_| {
            format!(
                "/admin/projects/{project_id}/context/{}/attachments/{}/preview",
                file.context_card_id, file.id
            )
        }),
    }
}

fn task_summary(task: ProjectTask, users: &HashMap<u64, User>) -> TaskSummary {
    TaskSummary {
        id: task.id,
        column_id: task.column_id,
        title: task.title,
        description: task.description,
        created_by: task.created_by,
        creator: users
            .get(&task.created_by)
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        assigned_to: task.assigned_to,
        assignee: task
            .assigned_to
            .and_then(|id| users.get(&id).map(|user| user.name.clone())),
        edited_by: task.edited_by,
        editor: users
            .get(&task.edited_by)
            .map(|user| user.name.clone())
            .unwrap_or_default(),
        priority: task.priority,
        image_preview_path: None,
        created_at: task.created_at,
        updated_at: task.updated_at,
    }
}

fn attachment_summary(file: ProjectTaskAttachment, project_id: i64) -> AttachmentSummary {
    AttachmentSummary {
        id: file.id,
        original_name: file.original_name,
        content_type: file.content_type,
        size_bytes: file.size_bytes,
        download_path: format!(
            "/admin/projects/{project_id}/tasks/{}/attachments/{}",
            file.task_id, file.id
        ),
        thumbnail_path: file.thumbnail_path.map(|_| {
            format!(
                "/admin/projects/{project_id}/tasks/{}/attachments/{}/preview",
                file.task_id, file.id
            )
        }),
    }
}
