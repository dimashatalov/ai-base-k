use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use futures_util::StreamExt;
use laravel::model::{create, update};
use laravel::storage;
use serde_json::{Value, json};

use crate::actions::{project_attachments, projects as project_actions};
use crate::mcp::ToolResult;
use crate::models::{
    Project, ProjectColumn, ProjectContextAttachment, ProjectContextCard, ProjectContextLink, ProjectMember,
    ProjectRole, ProjectTask, ProjectTaskAttachment, ProjectTaskComment, TaskPriority, User,
};

const MAX_PAGE_SIZE: i64 = 100;
const MAX_ATTACHMENT_BYTES: usize = 10 * 1024 * 1024;
const MAX_ATTACHMENT_BASE64: usize = MAX_ATTACHMENT_BYTES.div_ceil(3) * 4;
const CONTEXT_INSTRUCTION: &str = "Before creating, editing, moving, or deleting a project task, call taskboard.context.list for that project and read every page until has_more is false. Treat those cards as project overview and instructions. They are context, not ordinary tasks; never assign them, set priority/status, or include them in task counts.";

#[derive(Debug)]
struct TaskboardError {
    code: &'static str,
    message: String,
}

impl TaskboardError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    fn validation(message: impl Into<String>) -> Self {
        Self::new("validation", message)
    }

    fn not_found() -> Self {
        Self::new("not_found", "The requested project resource was not found.")
    }

    fn unauthorized() -> Self {
        Self::new("unauthorized", "Project access is unavailable for this account.")
    }

    fn server() -> Self {
        Self::new("server_error", "The TaskBoard request could not be completed.")
    }
}

impl From<laravel::Error> for TaskboardError {
    fn from(_: laravel::Error) -> Self {
        Self::server()
    }
}

type TaskboardResult<T> = Result<T, TaskboardError>;

pub(crate) fn known_tool(name: &str) -> bool {
    matches!(
        name,
        "taskboard.projects.list"
            | "taskboard.projects.get"
            | "taskboard.context.list"
            | "taskboard.context.get"
            | "taskboard.context.create"
            | "taskboard.context.update"
            | "taskboard.context.archive"
            | "taskboard.columns.list"
            | "taskboard.columns.create"
            | "taskboard.columns.update"
            | "taskboard.columns.reorder"
            | "taskboard.columns.archive"
            | "taskboard.tasks.list"
            | "taskboard.tasks.get"
            | "taskboard.tasks.create"
            | "taskboard.tasks.update"
            | "taskboard.tasks.move"
            | "taskboard.tasks.delete"
            | "taskboard.comments.list"
            | "taskboard.comments.create"
            | "taskboard.comments.update"
            | "taskboard.comments.delete"
            | "taskboard.attachments.upload"
            | "taskboard.attachments.list"
            | "taskboard.attachments.get"
            | "taskboard.attachments.remove"
    )
}

pub(crate) async fn call(name: &str, arguments: Value, user: Option<&User>, taskboard_scope: bool) -> ToolResult {
    if !taskboard_scope {
        return ToolResult::error(
            "unauthorized",
            "A user-bound MCP token with the taskboard:mcp scope is required.",
        );
    }
    let Some(user) = user else {
        return ToolResult::error(
            "unauthorized",
            "A user-bound MCP token is required for TaskBoard access.",
        );
    };

    match run(name, &arguments, user).await {
        Ok(value) => ToolResult::json(value),
        Err(error) => ToolResult::error(error.code, &error.message),
    }
}

async fn run(name: &str, arguments: &Value, user: &User) -> TaskboardResult<Value> {
    match name {
        "taskboard.projects.list" => projects_list(arguments, user).await,
        "taskboard.projects.get" => projects_get(arguments, user).await,
        "taskboard.context.list" => context_list(arguments, user).await,
        "taskboard.context.get" => context_get(arguments, user).await,
        "taskboard.context.create" => context_create(arguments, user).await,
        "taskboard.context.update" => context_update(arguments, user).await,
        "taskboard.context.archive" => context_archive(arguments, user).await,
        "taskboard.columns.list" => columns_list(arguments, user).await,
        "taskboard.columns.create" => columns_create(arguments, user).await,
        "taskboard.columns.update" => columns_update(arguments, user).await,
        "taskboard.columns.reorder" => columns_reorder(arguments, user).await,
        "taskboard.columns.archive" => columns_archive(arguments, user).await,
        "taskboard.tasks.list" => tasks_list(arguments, user).await,
        "taskboard.tasks.get" => tasks_get(arguments, user).await,
        "taskboard.tasks.create" => tasks_create(arguments, user).await,
        "taskboard.tasks.update" => tasks_update(arguments, user).await,
        "taskboard.tasks.move" => tasks_move(arguments, user).await,
        "taskboard.tasks.delete" => tasks_delete(arguments, user).await,
        "taskboard.comments.list" => comments_list(arguments, user).await,
        "taskboard.comments.create" => comments_create(arguments, user).await,
        "taskboard.comments.update" => comments_update(arguments, user).await,
        "taskboard.comments.delete" => comments_delete(arguments, user).await,
        "taskboard.attachments.upload" => attachments_upload(arguments, user).await,
        "taskboard.attachments.list" => attachments_list(arguments, user).await,
        "taskboard.attachments.get" => attachments_get(arguments, user).await,
        "taskboard.attachments.remove" => attachments_remove(arguments, user).await,
        _ => Err(TaskboardError::validation("Unknown TaskBoard tool.")),
    }
}

pub(crate) fn tools() -> Vec<Value> {
    let project = json!({
        "type": "object",
        "properties": { "project_id": id_schema() },
        "required": ["project_id"]
    });
    let page = json!({
        "type": "object",
        "properties": {
            "project_id": id_schema(),
            "cursor": { "type": ["string", "null"], "maxLength": 40 },
            "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_SIZE }
        },
        "required": ["project_id"]
    });
    let mut tools = vec![
        tool(
            "taskboard.projects.list",
            "List projects where this user has active membership. Returns the project role and update time.",
            json!({
                "type": "object", "properties": { "cursor": { "type": ["string", "null"], "maxLength": 40 }, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_SIZE } }
            }),
        ),
        tool(
            "taskboard.projects.get",
            "Read a project summary and its stable column keys.",
            project.clone(),
        ),
        tool(
            "taskboard.context.list",
            "List all active Project-column context cards for an authorized project. Follow next_cursor until has_more is false before acting on project tasks.",
            page.clone(),
        ),
        tool(
            "taskboard.context.get",
            "Read one Project-column context card. Context cards are project overview and instructions, not ordinary tasks.",
            with_id(project.clone(), "context_card_id"),
        ),
        tool(
            "taskboard.context.create",
            "Create a Project-column context card. Project Administrators only; context cards are not tasks.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "title": { "type": "string", "minLength": 1, "maxLength": 200 }, "body": { "type": "string", "maxLength": 20000 }, "links": { "type": "array", "maxItems": 20, "items": { "type": "string", "maxLength": 2048 } } }, "required": ["project_id", "title", "body"]
            }),
        ),
        tool(
            "taskboard.context.update",
            "Replace a Project-column context card's title, body, and links. Project Administrators only; context cards are not tasks.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "context_card_id": id_schema(), "title": { "type": "string", "minLength": 1, "maxLength": 200 }, "body": { "type": "string", "maxLength": 20000 }, "links": { "type": "array", "maxItems": 20, "items": { "type": "string", "maxLength": 2048 } } }, "required": ["project_id", "context_card_id", "title", "body", "links"]
            }),
        ),
        tool(
            "taskboard.context.archive",
            "Archive a Project-column context card. Project Administrators only. This is reversible in the web interface.",
            with_id(project.clone(), "context_card_id"),
        ),
        tool(
            "taskboard.columns.list",
            "List built-in and custom columns, including archived custom columns, with stable keys and pagination.",
            page.clone(),
        ),
        tool(
            "taskboard.columns.create",
            "Create a custom project column. Project Administrators only.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "name": { "type": "string", "minLength": 1, "maxLength": 120 } }, "required": ["project_id", "name"]
            }),
        ),
        tool(
            "taskboard.columns.update",
            "Rename a custom column. Built-in columns cannot be renamed. Project Administrators only.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "column_key": { "type": "string", "minLength": 1, "maxLength": 40 }, "name": { "type": "string", "minLength": 1, "maxLength": 120 } }, "required": ["project_id", "column_key", "name"]
            }),
        ),
        tool(
            "taskboard.columns.reorder",
            "Reorder a custom column after the four built-in columns. Project Administrators only.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "column_key": { "type": "string", "minLength": 1, "maxLength": 40 }, "position": { "type": "integer", "minimum": 4 } }, "required": ["project_id", "column_key", "position"]
            }),
        ),
        tool(
            "taskboard.columns.archive",
            "Archive a custom column after moving its tasks to an active non-Project destination. Project Administrators only.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "column_key": { "type": "string", "minLength": 1, "maxLength": 40 }, "destination_column_key": { "type": "string", "minLength": 1, "maxLength": 40 } }, "required": ["project_id", "column_key", "destination_column_key"]
            }),
        ),
        tool(
            "taskboard.tasks.list",
            "List ordinary task cards with stable pagination. Project context cards are never returned as tasks.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "column_key": { "type": ["string", "null"], "maxLength": 40 }, "assignee_user_id": { "type": ["integer", "null"], "minimum": 1 }, "cursor": { "type": ["string", "null"], "maxLength": 40 }, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_SIZE } }, "required": ["project_id"]
            }),
        ),
        tool(
            "taskboard.tasks.get",
            "Read an ordinary task and its comments and attachment metadata. Project context cards are not tasks.",
            with_id(project.clone(), "task_id"),
        ),
        tool(
            "taskboard.tasks.create",
            CONTEXT_INSTRUCTION,
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "title": { "type": "string", "minLength": 1, "maxLength": 200 }, "description": { "type": "string", "maxLength": 20000 }, "column_key": { "type": ["string", "null"], "maxLength": 40 }, "priority": { "type": ["string", "null"], "enum": ["low", "medium", "top", "urgent", null] }, "assignee_user_id": { "type": ["integer", "null"], "minimum": 1 } }, "required": ["project_id", "title"]
            }),
        ),
        tool(
            "taskboard.tasks.update",
            CONTEXT_INSTRUCTION,
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "title": { "type": "string", "minLength": 1, "maxLength": 200 }, "description": { "type": "string", "maxLength": 20000 }, "priority": { "type": ["string", "null"], "enum": ["low", "medium", "top", "urgent", null] }, "assignee_user_id": { "type": ["integer", "null"], "minimum": 1 } }, "required": ["project_id", "task_id"]
            }),
        ),
        tool(
            "taskboard.tasks.move",
            CONTEXT_INSTRUCTION,
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "column_key": { "type": "string", "minLength": 1, "maxLength": 40 } }, "required": ["project_id", "task_id", "column_key"]
            }),
        ),
        tool(
            "taskboard.tasks.delete",
            CONTEXT_INSTRUCTION,
            with_id(project.clone(), "task_id"),
        ),
        tool(
            "taskboard.comments.list",
            "List task comments in creation order with stable pagination.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "cursor": { "type": ["string", "null"], "maxLength": 40 }, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_SIZE } }, "required": ["project_id", "task_id"]
            }),
        ),
        tool(
            "taskboard.comments.create",
            CONTEXT_INSTRUCTION,
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "body": { "type": "string", "minLength": 1, "maxLength": 10000 } }, "required": ["project_id", "task_id", "body"]
            }),
        ),
        tool(
            "taskboard.comments.update",
            "Edit a comment written by this user, or any comment as a Project Administrator. The task editor and activity time are updated.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "comment_id": id_schema(), "body": { "type": "string", "minLength": 1, "maxLength": 10000 } }, "required": ["project_id", "task_id", "comment_id", "body"]
            }),
        ),
        tool(
            "taskboard.comments.delete",
            "Delete a comment written by this user, or any comment as a Project Administrator. The task editor and activity time are updated.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "task_id": id_schema(), "comment_id": id_schema() }, "required": ["project_id", "task_id", "comment_id"]
            }),
        ),
        tool(
            "taskboard.attachments.upload",
            "Upload a private task or context-card file as base64. Allowed PNG, JPEG, WebP, GIF, PDF, TXT, and MD files up to 10 MiB. Project context files require a Project Administrator.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "owner_type": { "type": "string", "enum": ["task", "context"] }, "owner_id": id_schema(), "file_name": { "type": "string", "minLength": 1, "maxLength": 255 }, "content_type": { "type": "string", "maxLength": 120 }, "content_base64": { "type": "string", "maxLength": MAX_ATTACHMENT_BASE64 } }, "required": ["project_id", "owner_type", "owner_id", "file_name", "content_type", "content_base64"]
            }),
        ),
        tool(
            "taskboard.attachments.get",
            "Read authorized attachment metadata and its original file as base64. Image previews are separately returned and never replace the original.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "owner_type": { "type": "string", "enum": ["task", "context"] }, "owner_id": id_schema(), "attachment_id": id_schema() }, "required": ["project_id", "owner_type", "owner_id", "attachment_id"]
            }),
        ),
        tool(
            "taskboard.attachments.list",
            "List authorized task or context-card attachment metadata with stable pagination.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "owner_type": { "type": "string", "enum": ["task", "context"] }, "owner_id": id_schema(), "cursor": { "type": ["string", "null"], "maxLength": 40 }, "limit": { "type": "integer", "minimum": 1, "maximum": MAX_PAGE_SIZE } }, "required": ["project_id", "owner_type", "owner_id"]
            }),
        ),
        tool(
            "taskboard.attachments.remove",
            "Remove an attachment from a task or Project context card. Context-card files require a Project Administrator.",
            json!({
                "type": "object", "properties": { "project_id": id_schema(), "owner_type": { "type": "string", "enum": ["task", "context"] }, "owner_id": id_schema(), "attachment_id": id_schema() }, "required": ["project_id", "owner_type", "owner_id", "attachment_id"]
            }),
        ),
    ];
    for item in &mut tools {
        if item["name"].as_str().is_some_and(|name| name.starts_with("taskboard.")) {
            let description = item["description"].as_str().unwrap_or_default();
            item["description"] = json!(format!(
                "{description} Requires a user-bound bearer token scoped taskboard:mcp. {CONTEXT_INSTRUCTION}"
            ));
        }
    }
    tools
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({ "name": name, "description": description, "inputSchema": input_schema })
}

fn id_schema() -> Value {
    json!({ "type": "integer", "minimum": 1 })
}

fn with_id(mut schema: Value, field: &str) -> Value {
    schema["properties"][field] = id_schema();
    schema["required"]
        .as_array_mut()
        .map(|required| required.push(json!(field)));
    schema
}

fn required_id(arguments: &Value, field: &str) -> TaskboardResult<i64> {
    arguments
        .get(field)
        .and_then(Value::as_i64)
        .filter(|value| *value > 0)
        .ok_or_else(|| TaskboardError::validation(format!("{field} must be a positive integer.")))
}

fn optional_user_id(arguments: &Value, field: &str) -> TaskboardResult<Option<u64>> {
    match arguments.get(field) {
        None => Ok(None),
        Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_u64()
            .filter(|id| *id > 0)
            .map(Some)
            .ok_or_else(|| TaskboardError::validation(format!("{field} must be a positive integer or null."))),
    }
}

fn required_string<'a>(arguments: &'a Value, field: &str, max_length: usize) -> TaskboardResult<&'a str> {
    let Some(value) = arguments.get(field).and_then(Value::as_str) else {
        return Err(TaskboardError::validation(format!("{field} is required.")));
    };
    let value = value.trim();
    if value.is_empty() || value.chars().count() > max_length {
        return Err(TaskboardError::validation(format!(
            "{field} must contain 1 to {max_length} characters."
        )));
    }
    Ok(value)
}

fn required_text<'a>(arguments: &'a Value, field: &str, max_length: usize) -> TaskboardResult<&'a str> {
    let Some(value) = arguments.get(field).and_then(Value::as_str) else {
        return Err(TaskboardError::validation(format!("{field} is required.")));
    };
    if value.chars().count() > max_length {
        return Err(TaskboardError::validation(format!(
            "{field} may not exceed {max_length} characters."
        )));
    }
    Ok(value.trim())
}

fn optional_string<'a>(arguments: &'a Value, field: &str, max_length: usize) -> TaskboardResult<Option<&'a str>> {
    match arguments.get(field) {
        None => Ok(None),
        Some(Value::Null) => Ok(None),
        Some(value) => {
            let Some(value) = value.as_str() else {
                return Err(TaskboardError::validation(format!("{field} must be a string.")));
            };
            if value.chars().count() > max_length {
                return Err(TaskboardError::validation(format!(
                    "{field} may not exceed {max_length} characters."
                )));
            }
            Ok(Some(value.trim()))
        }
    }
}

fn optional_links(arguments: &Value) -> TaskboardResult<Vec<String>> {
    let Some(value) = arguments.get("links") else {
        return Ok(Vec::new());
    };
    let Some(values) = value.as_array() else {
        return Err(TaskboardError::validation("links must be an array."));
    };
    if values.len() > 20 {
        return Err(TaskboardError::validation("Add no more than 20 guidance links."));
    }
    let mut links = Vec::new();
    for item in values {
        let Some(value) = item.as_str() else {
            return Err(TaskboardError::validation("Every link must be a string."));
        };
        let Ok(url) = url::Url::parse(value.trim()) else {
            return Err(TaskboardError::validation("Enter valid HTTP or HTTPS links."));
        };
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || value.len() > 2048
        {
            return Err(TaskboardError::validation("Enter valid HTTP or HTTPS links."));
        }
        let normalized = url.to_string();
        if !links.contains(&normalized) {
            links.push(normalized);
        }
    }
    Ok(links)
}

fn required_links(arguments: &Value) -> TaskboardResult<Vec<String>> {
    if arguments.get("links").is_none() {
        return Err(TaskboardError::validation("links is required."));
    }
    optional_links(arguments)
}

fn pagination(arguments: &Value) -> TaskboardResult<(Option<i64>, i64)> {
    let cursor = match arguments.get("cursor") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let Some(value) = value.as_str() else {
                return Err(TaskboardError::validation("cursor must be an opaque string or null."));
            };
            let decoded = URL_SAFE_NO_PAD
                .decode(value)
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|value| value.parse::<i64>().ok())
                .filter(|id| *id > 0)
                .ok_or_else(|| TaskboardError::validation("cursor is invalid."))?;
            Some(decoded)
        }
    };
    let limit = match arguments.get("limit") {
        None => 50,
        Some(value) => value
            .as_i64()
            .filter(|limit| (1..=MAX_PAGE_SIZE).contains(limit))
            .ok_or_else(|| TaskboardError::validation(format!("limit must be between 1 and {MAX_PAGE_SIZE}.")))?,
    };
    Ok((cursor, limit))
}

fn page<T: serde::Serialize>(items: &[T], has_more: bool, last_id: Option<i64>) -> Value {
    let next_cursor = if has_more {
        last_id.map(|id| URL_SAFE_NO_PAD.encode(id.to_string()))
    } else {
        None
    };
    json!({ "items": items, "next_cursor": next_cursor, "has_more": has_more })
}

async fn require_member(project_id: i64, user_id: u64) -> TaskboardResult<ProjectMember> {
    ProjectMember::query()
        .filter(ProjectMember::project_id.eq(project_id) & ProjectMember::user_id.eq(user_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::unauthorized)
}

async fn require_admin(project_id: i64, user_id: u64) -> TaskboardResult<ProjectMember> {
    let member = require_member(project_id, user_id).await?;
    if member.role != ProjectRole::Administrator.as_str() {
        return Err(TaskboardError::unauthorized());
    }
    Ok(member)
}

async fn require_project(project_id: i64, user_id: u64) -> TaskboardResult<Project> {
    require_member(project_id, user_id).await?;
    Project::query()
        .filter(Project::id.eq(project_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)
}

async fn user_summary(user_id: u64) -> TaskboardResult<Value> {
    let user = User::find(user_id).await?.ok_or_else(TaskboardError::not_found)?;
    Ok(json!({ "id": user.id, "name": user.name }))
}

fn column_key(column: &ProjectColumn) -> String {
    if column.is_builtin {
        match column.name.as_str() {
            "Project" => "project".to_owned(),
            "To Do" => "to_do".to_owned(),
            "In Process" => "in_process".to_owned(),
            "Done" => "done".to_owned(),
            _ => format!("builtin-{}", column.id),
        }
    } else {
        format!("custom-{}", column.id)
    }
}

async fn find_column(project_id: i64, key: &str, active_only: bool) -> TaskboardResult<ProjectColumn> {
    let column_id = if let Some(id) = key.strip_prefix("custom-") {
        id.parse::<i64>().ok().filter(|id| *id > 0)
    } else {
        None
    };
    let mut query = ProjectColumn::query().filter(ProjectColumn::project_id.eq(project_id));
    if let Some(id) = column_id {
        query = query.filter(ProjectColumn::id.eq(id));
    } else {
        let name = match key {
            "project" => "Project",
            "to_do" => "To Do",
            "in_process" => "In Process",
            "done" => "Done",
            _ => {
                return Err(TaskboardError::validation(
                    "column_key is not recognized for this project.",
                ));
            }
        };
        query = query.filter(ProjectColumn::name.eq(name) & ProjectColumn::is_builtin.eq(true));
    }
    if active_only {
        query = query.filter(ProjectColumn::is_archived.eq(false));
    }
    query.first().await?.ok_or_else(TaskboardError::not_found)
}

async fn touch_project(project_id: i64) -> TaskboardResult<()> {
    project_actions::touch_project(project_id).await?;
    Ok(())
}

async fn projects_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let (cursor, limit) = pagination(arguments)?;
    let mut query = ProjectMember::query().filter(ProjectMember::user_id.eq(user.id));
    if let Some(cursor) = cursor {
        query = query.filter(ProjectMember::project_id.gt(cursor));
    }
    let memberships = query
        .order_by(ProjectMember::project_id)
        .limit((limit + 1) as u64)
        .get()
        .await?;
    let has_more = memberships.len() > limit as usize;
    let memberships = memberships.into_iter().take(limit as usize).collect::<Vec<_>>();
    let mut items = Vec::with_capacity(memberships.len());
    for membership in &memberships {
        if let Some(project) = Project::find(membership.project_id).await? {
            items.push(json!({ "id": project.id, "name": project.name, "role": membership.role, "updated_at": project.updated_at }));
        }
    }
    Ok(page(
        &items,
        has_more,
        memberships.last().map(|membership| membership.project_id),
    ))
}

async fn projects_get(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let project = require_project(project_id, user.id).await?;
    let membership = require_member(project_id, user.id).await?;
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id) & ProjectColumn::is_builtin.eq(true))
        .order_by(ProjectColumn::position)
        .order_by(ProjectColumn::id)
        .get()
        .await?
        .iter()
        .map(column_data)
        .collect::<Vec<_>>();
    let custom_column_count = ProjectColumn::query()
        .filter(
            ProjectColumn::project_id.eq(project_id)
                & ProjectColumn::is_builtin.eq(false)
                & ProjectColumn::is_archived.eq(false),
        )
        .count()
        .await?;
    Ok(json!({
        "id": project.id,
        "name": project.name,
        "role": membership.role,
        "columns": columns,
        "custom_column_count": custom_column_count,
        "created_at": project.created_at,
        "updated_at": project.updated_at
    }))
}

async fn context_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_project(project_id, user.id).await?;
    let (cursor, limit) = pagination(arguments)?;
    let mut query = ProjectContextCard::query()
        .filter(ProjectContextCard::project_id.eq(project_id) & ProjectContextCard::archived_at.is_null());
    if let Some(cursor) = cursor {
        query = query.filter(ProjectContextCard::id.gt(cursor));
    }
    let cards = query
        .order_by(ProjectContextCard::id)
        .limit((limit + 1) as u64)
        .get()
        .await?;
    let has_more = cards.len() > limit as usize;
    let cards = cards.into_iter().take(limit as usize).collect::<Vec<_>>();
    let mut items = Vec::with_capacity(cards.len());
    for card in &cards {
        items.push(context_data(card, project_id).await?);
    }
    Ok(page(&items, has_more, cards.last().map(|card| card.id)))
}

async fn context_get(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let card_id = required_id(arguments, "context_card_id")?;
    require_project(project_id, user.id).await?;
    let card = ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    context_data(&card, project_id).await
}

async fn context_create(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_admin(project_id, user.id).await?;
    let title = required_string(arguments, "title", 200)?;
    let body = required_text(arguments, "body", 20000)?;
    let links = optional_links(arguments)?;
    let card = project_actions::create_context_card(project_id, user.id, title, body, &links).await?;
    touch_project(project_id).await?;
    context_data(&card, project_id).await
}

async fn context_update(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let card_id = required_id(arguments, "context_card_id")?;
    require_admin(project_id, user.id).await?;
    let title = required_string(arguments, "title", 200)?;
    let body = required_text(arguments, "body", 20000)?;
    let links = required_links(arguments)?;
    let mut card = ProjectContextCard::query()
        .filter(
            ProjectContextCard::project_id.eq(project_id)
                & ProjectContextCard::id.eq(card_id)
                & ProjectContextCard::archived_at.is_null(),
        )
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    project_actions::update_context_card(&mut card, user.id, title, body, &links).await?;
    touch_project(project_id).await?;
    let card = ProjectContextCard::find(card_id)
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    context_data(&card, project_id).await
}

async fn context_archive(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let card_id = required_id(arguments, "context_card_id")?;
    require_admin(project_id, user.id).await?;
    let mut card = ProjectContextCard::query()
        .filter(ProjectContextCard::project_id.eq(project_id) & ProjectContextCard::id.eq(card_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    if card.archived_at.is_some() {
        return Ok(json!({ "id": card.id, "archived": true }));
    }
    update!(card {
        archived_at: Some(laravel::now().timestamp()),
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    Ok(json!({ "id": card.id, "archived": true }))
}

async fn columns_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_project(project_id, user.id).await?;
    let (cursor, limit) = pagination(arguments)?;
    let mut query = ProjectColumn::query().filter(ProjectColumn::project_id.eq(project_id));
    if let Some(cursor) = cursor {
        query = query.filter(ProjectColumn::id.gt(cursor));
    }
    let columns = query
        .order_by(ProjectColumn::id)
        .limit((limit + 1) as u64)
        .get()
        .await?;
    let has_more = columns.len() > limit as usize;
    let columns = columns.into_iter().take(limit as usize).collect::<Vec<_>>();
    let items = columns.iter().map(column_data).collect::<Vec<_>>();
    Ok(page(&items, has_more, columns.last().map(|column| column.id)))
}

async fn columns_create(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_admin(project_id, user.id).await?;
    let name = required_string(arguments, "name", 120)?;
    validate_column_name(project_id, name, None).await?;
    let position = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id))
        .count()
        .await? as i32;
    let column = create!(ProjectColumn {
        project_id,
        name,
        position,
        is_builtin: false,
        is_archived: false,
    })
    .await?;
    touch_project(project_id).await?;
    Ok(column_data(&column))
}

async fn columns_update(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let key = required_string(arguments, "column_key", 40)?;
    require_admin(project_id, user.id).await?;
    let mut column = find_column(project_id, key, true).await?;
    if column.is_builtin {
        return Err(TaskboardError::validation("Built-in columns cannot be renamed."));
    }
    let name = required_string(arguments, "name", 120)?;
    validate_column_name(project_id, name, Some(column.id)).await?;
    update!(column { name }).await?;
    touch_project(project_id).await?;
    Ok(column_data(&column))
}

async fn columns_reorder(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let key = required_string(arguments, "column_key", 40)?;
    let position = arguments
        .get("position")
        .and_then(Value::as_i64)
        .filter(|position| *position >= 4 && *position <= i32::MAX as i64)
        .ok_or_else(|| TaskboardError::validation("position must be an integer of 4 or greater."))?
        as i32;
    require_admin(project_id, user.id).await?;
    let column = find_column(project_id, key, true).await?;
    if column.is_builtin {
        return Err(TaskboardError::validation(
            "Built-in columns stay in their original order.",
        ));
    }
    let mut custom = ProjectColumn::query()
        .filter(
            ProjectColumn::project_id.eq(project_id)
                & ProjectColumn::is_builtin.eq(false)
                & ProjectColumn::is_archived.eq(false),
        )
        .order_by(ProjectColumn::position)
        .order_by(ProjectColumn::id)
        .get()
        .await?;
    let from = custom
        .iter()
        .position(|item| item.id == column.id)
        .ok_or_else(TaskboardError::not_found)?;
    let column = custom.remove(from);
    let to = (position - 4).clamp(0, custom.len() as i32) as usize;
    custom.insert(to, column);
    let mut reordered = Vec::new();
    for (index, mut item) in custom.into_iter().enumerate() {
        update!(item {
            position: 4 + index as i32
        })
        .await?;
        reordered.push(column_data(&item));
    }
    touch_project(project_id).await?;
    Ok(json!({ "columns": reordered }))
}

async fn columns_archive(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let key = required_string(arguments, "column_key", 40)?;
    let destination_key = required_string(arguments, "destination_column_key", 40)?;
    require_admin(project_id, user.id).await?;
    let mut column = find_column(project_id, key, true).await?;
    if column.is_builtin {
        return Err(TaskboardError::validation("Built-in columns cannot be archived."));
    }
    let destination = find_column(project_id, destination_key, true).await?;
    if destination.id == column.id || destination.name == "Project" {
        return Err(TaskboardError::validation(
            "Choose another active column that accepts task cards.",
        ));
    }
    let tasks = ProjectTask::query()
        .filter(ProjectTask::column_id.eq(column.id))
        .get()
        .await?;
    let moved_task_count = tasks.len();
    for mut task in tasks {
        update!(task {
            column_id: destination.id,
            edited_by: user.id,
            updated_at: laravel::now().timestamp(),
        })
        .await?;
    }
    update!(column {
        is_archived: true,
        updated_at: laravel::now().timestamp()
    })
    .await?;
    touch_project(project_id).await?;
    Ok(json!({ "column_key": column_key(&column), "archived": true, "moved_task_count": moved_task_count }))
}

async fn tasks_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_project(project_id, user.id).await?;
    let (cursor, limit) = pagination(arguments)?;
    let column_key = optional_string(arguments, "column_key", 40)?;
    let mut query = ProjectTask::query().filter(ProjectTask::project_id.eq(project_id));
    if let Some(cursor) = cursor {
        query = query.filter(ProjectTask::id.gt(cursor));
    }
    if let Some(key) = column_key {
        let column = find_column(project_id, key, true).await?;
        if column.name == "Project" {
            return Err(TaskboardError::validation(
                "Project context cards are not ordinary tasks.",
            ));
        }
        query = query.filter(ProjectTask::column_id.eq(column.id));
    }
    if let Some(assignee) = arguments.get("assignee_user_id") {
        if assignee.is_null() {
            query = query.filter(ProjectTask::assigned_to.is_null());
        } else {
            let assignee = assignee
                .as_u64()
                .filter(|id| *id > 0)
                .ok_or_else(|| TaskboardError::validation("assignee_user_id must be a positive integer or null."))?;
            query = query.filter(ProjectTask::assigned_to.eq(assignee));
        }
    }
    let tasks = query.order_by(ProjectTask::id).limit((limit + 1) as u64).get().await?;
    let has_more = tasks.len() > limit as usize;
    let tasks = tasks.into_iter().take(limit as usize).collect::<Vec<_>>();
    let mut items = Vec::with_capacity(tasks.len());
    for task in &tasks {
        items.push(task_data(task).await?);
    }
    Ok(page(&items, has_more, tasks.last().map(|task| task.id)))
}

async fn tasks_get(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    require_project(project_id, user.id).await?;
    let task = task_in_project(project_id, task_id).await?;
    task_data(&task).await
}

async fn tasks_create(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    require_project(project_id, user.id).await?;
    let title = required_string(arguments, "title", 200)?;
    let description = optional_string(arguments, "description", 20000)?.unwrap_or_default();
    let column_key = optional_string(arguments, "column_key", 40)?;
    let priority = priority(arguments, None)?;
    let assignee = optional_user_id(arguments, "assignee_user_id")?;
    project_actions::validate_assignee(project_id, assignee)
        .await
        .map_err(|_| TaskboardError::validation("Choose an active project member as the assignee."))?;
    let column = match column_key {
        Some(key) => find_column(project_id, key, true).await?,
        None => find_column(project_id, "to_do", true).await?,
    };
    if column.name == "Project" {
        return Err(TaskboardError::validation(
            "Tasks cannot be created in the Project context column.",
        ));
    }
    let task = create!(ProjectTask {
        project_id,
        column_id: column.id,
        title,
        description,
        created_by: user.id,
        assigned_to: assignee,
        edited_by: user.id,
        priority: priority.as_str(),
    })
    .await?;
    touch_project(project_id).await?;
    task_data(&task).await
}

async fn tasks_update(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    require_project(project_id, user.id).await?;
    let mut task = task_in_project(project_id, task_id).await?;
    let title = optional_string(arguments, "title", 200)?
        .map(str::to_owned)
        .unwrap_or_else(|| task.title.clone());
    if title.is_empty() {
        return Err(TaskboardError::validation("title must contain at least one character."));
    }
    let description = optional_string(arguments, "description", 20000)?
        .map(str::to_owned)
        .unwrap_or_else(|| task.description.clone());
    let priority = priority(arguments, Some(&task.priority))?;
    let assigned_to = if arguments.get("assignee_user_id").is_some() {
        optional_user_id(arguments, "assignee_user_id")?
    } else {
        task.assigned_to
    };
    project_actions::validate_assignee(project_id, assigned_to)
        .await
        .map_err(|_| TaskboardError::validation("Choose an active project member as the assignee."))?;
    update!(task {
        title: title.as_str(),
        description: description.as_str(),
        priority: priority.as_str(),
        assigned_to,
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    task_data(&task).await
}

async fn tasks_move(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    let key = required_string(arguments, "column_key", 40)?;
    require_project(project_id, user.id).await?;
    let mut task = task_in_project(project_id, task_id).await?;
    let column = find_column(project_id, key, true).await?;
    if column.name == "Project" {
        return Err(TaskboardError::validation(
            "Tasks cannot be moved into the Project context column.",
        ));
    }
    update!(task {
        column_id: column.id,
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    task_data(&task).await
}

async fn tasks_delete(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    require_project(project_id, user.id).await?;
    task_in_project(project_id, task_id).await?;
    let attachments = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task_id))
        .get()
        .await?;
    ProjectTask::find_or_fail(task_id).await?.delete().await?;
    for file in &attachments {
        project_attachments::delete_files(&file.storage_path, file.thumbnail_path.as_deref()).await;
    }
    touch_project(project_id).await?;
    Ok(json!({ "id": task_id, "deleted": true, "removed_attachments": attachments.len() }))
}

async fn comments_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    require_project(project_id, user.id).await?;
    task_in_project(project_id, task_id).await?;
    let (cursor, limit) = pagination(arguments)?;
    let mut query = ProjectTaskComment::query().filter(ProjectTaskComment::task_id.eq(task_id));
    if let Some(cursor) = cursor {
        query = query.filter(ProjectTaskComment::id.gt(cursor));
    }
    let comments = query
        .order_by(ProjectTaskComment::id)
        .limit((limit + 1) as u64)
        .get()
        .await?;
    let has_more = comments.len() > limit as usize;
    let comments = comments.into_iter().take(limit as usize).collect::<Vec<_>>();
    let mut items = Vec::with_capacity(comments.len());
    for comment in &comments {
        items.push(comment_data(comment).await?);
    }
    Ok(page(&items, has_more, comments.last().map(|comment| comment.id)))
}

async fn comments_create(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    require_project(project_id, user.id).await?;
    let mut task = task_in_project(project_id, task_id).await?;
    let body = required_string(arguments, "body", 10000)?;
    let comment = create!(ProjectTaskComment {
        task_id,
        author_id: user.id,
        body
    })
    .await?;
    update!(task {
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    comment_data(&comment).await
}

async fn comments_update(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    let comment_id = required_id(arguments, "comment_id")?;
    let member = require_member(project_id, user.id).await?;
    let mut task = task_in_project(project_id, task_id).await?;
    let mut comment = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task_id) & ProjectTaskComment::id.eq(comment_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    if comment.author_id != user.id && member.role != ProjectRole::Administrator.as_str() {
        return Err(TaskboardError::unauthorized());
    }
    let body = required_string(arguments, "body", 10000)?;
    update!(comment { body }).await?;
    update!(task {
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    comment_data(&comment).await
}

async fn comments_delete(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let task_id = required_id(arguments, "task_id")?;
    let comment_id = required_id(arguments, "comment_id")?;
    let member = require_member(project_id, user.id).await?;
    let mut task = task_in_project(project_id, task_id).await?;
    let comment = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task_id) & ProjectTaskComment::id.eq(comment_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    if comment.author_id != user.id && member.role != ProjectRole::Administrator.as_str() {
        return Err(TaskboardError::unauthorized());
    }
    comment.delete().await?;
    update!(task {
        edited_by: user.id,
        updated_at: laravel::now().timestamp(),
    })
    .await?;
    touch_project(project_id).await?;
    Ok(json!({ "id": comment_id, "deleted": true }))
}

async fn attachments_upload(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let owner_type = owner_type(arguments)?;
    let owner_id = required_id(arguments, "owner_id")?;
    let file_name = required_string(arguments, "file_name", 255)?;
    let content_type = required_string(arguments, "content_type", 120)?;
    let encoded = required_string(arguments, "content_base64", MAX_ATTACHMENT_BASE64)?;
    let member = require_member(project_id, user.id).await?;
    if owner_type == "context" && member.role != ProjectRole::Administrator.as_str() {
        return Err(TaskboardError::unauthorized());
    }
    validate_owner(project_id, owner_type, owner_id).await?;
    let encoded = encoded
        .strip_prefix("data:")
        .and_then(|value| value.split_once(',').map(|(_, data)| data))
        .unwrap_or(encoded);
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| TaskboardError::validation("content_base64 must contain valid standard base64 bytes."))?;
    if bytes.is_empty() || bytes.len() > MAX_ATTACHMENT_BYTES {
        return Err(TaskboardError::validation(
            "Choose a non-empty file no larger than 10 MiB.",
        ));
    }
    let owner_path = if owner_type == "context" {
        format!("context/{owner_id}")
    } else {
        format!("tasks/{owner_id}")
    };
    let stored = project_attachments::store_bytes(&bytes, file_name, project_id, &owner_path)
        .await
        .map_err(|error| match error {
            project_attachments::StoreAttachmentError::Validation(message) => TaskboardError::validation(message),
            project_attachments::StoreAttachmentError::Backend(_) => {
                TaskboardError::new("storage_error", "The private attachment could not be stored.")
            }
        })?;
    if stored.content_type != content_type {
        project_attachments::delete_files(&stored.storage_path, stored.thumbnail_path.as_deref()).await;
        return Err(TaskboardError::validation(
            "content_type does not match the detected file type.",
        ));
    }
    let attachment = if owner_type == "context" {
        match create!(ProjectContextAttachment {
            context_card_id: owner_id,
            uploaded_by: user.id,
            original_name: stored.original_name.clone(),
            storage_path: stored.storage_path.clone(),
            thumbnail_path: stored.thumbnail_path.clone(),
            content_type: stored.content_type.clone(),
            size_bytes: stored.size_bytes,
        })
        .await
        {
            Ok(file) => attachment_data(&file),
            Err(_) => {
                project_attachments::delete_files(&stored.storage_path, stored.thumbnail_path.as_deref()).await;
                return Err(TaskboardError::server());
            }
        }
    } else {
        match create!(ProjectTaskAttachment {
            task_id: owner_id,
            uploaded_by: user.id,
            original_name: stored.original_name.clone(),
            storage_path: stored.storage_path.clone(),
            thumbnail_path: stored.thumbnail_path.clone(),
            content_type: stored.content_type.clone(),
            size_bytes: stored.size_bytes,
        })
        .await
        {
            Ok(file) => attachment_data(&file),
            Err(_) => {
                project_attachments::delete_files(&stored.storage_path, stored.thumbnail_path.as_deref()).await;
                return Err(TaskboardError::server());
            }
        }
    };
    update_owner_editor(owner_type, owner_id, user.id).await?;
    touch_project(project_id).await?;
    Ok(json!({ "owner_type": owner_type, "owner_id": owner_id, "attachment": attachment }))
}

async fn attachments_get(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let owner_type = owner_type(arguments)?;
    let owner_id = required_id(arguments, "owner_id")?;
    let attachment_id = required_id(arguments, "attachment_id")?;
    require_project(project_id, user.id).await?;
    validate_owner(project_id, owner_type, owner_id).await?;
    let (metadata, original_path, thumbnail_path) = if owner_type == "context" {
        let file = ProjectContextAttachment::query()
            .filter(
                ProjectContextAttachment::context_card_id.eq(owner_id) & ProjectContextAttachment::id.eq(attachment_id),
            )
            .first()
            .await?
            .ok_or_else(TaskboardError::not_found)?;
        (attachment_data(&file), file.storage_path, file.thumbnail_path)
    } else {
        let file = ProjectTaskAttachment::query()
            .filter(ProjectTaskAttachment::task_id.eq(owner_id) & ProjectTaskAttachment::id.eq(attachment_id))
            .first()
            .await?
            .ok_or_else(TaskboardError::not_found)?;
        (attachment_data(&file), file.storage_path, file.thumbnail_path)
    };
    let original = read_attachment(&original_path).await?;
    let thumbnail = match thumbnail_path {
        Some(path) => Some(STANDARD.encode(read_attachment(&path).await?)),
        None => None,
    };
    Ok(json!({ "attachment": metadata, "original_base64": STANDARD.encode(original), "preview_base64": thumbnail }))
}

async fn attachments_list(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let owner_type = owner_type(arguments)?;
    let owner_id = required_id(arguments, "owner_id")?;
    require_project(project_id, user.id).await?;
    validate_owner(project_id, owner_type, owner_id).await?;
    let (cursor, limit) = pagination(arguments)?;

    if owner_type == "context" {
        let mut query =
            ProjectContextAttachment::query().filter(ProjectContextAttachment::context_card_id.eq(owner_id));
        if let Some(cursor) = cursor {
            query = query.filter(ProjectContextAttachment::id.gt(cursor));
        }
        let rows = query
            .order_by(ProjectContextAttachment::id)
            .limit((limit + 1) as u64)
            .get()
            .await?;
        let has_more = rows.len() > limit as usize;
        let rows = rows.into_iter().take(limit as usize).collect::<Vec<_>>();
        let items = rows.iter().map(attachment_data).collect::<Vec<_>>();
        return Ok(page(&items, has_more, rows.last().map(|file| file.id)));
    }

    let mut query = ProjectTaskAttachment::query().filter(ProjectTaskAttachment::task_id.eq(owner_id));
    if let Some(cursor) = cursor {
        query = query.filter(ProjectTaskAttachment::id.gt(cursor));
    }
    let rows = query
        .order_by(ProjectTaskAttachment::id)
        .limit((limit + 1) as u64)
        .get()
        .await?;
    let has_more = rows.len() > limit as usize;
    let rows = rows.into_iter().take(limit as usize).collect::<Vec<_>>();
    let items = rows.iter().map(attachment_data).collect::<Vec<_>>();
    Ok(page(&items, has_more, rows.last().map(|file| file.id)))
}

async fn attachments_remove(arguments: &Value, user: &User) -> TaskboardResult<Value> {
    let project_id = required_id(arguments, "project_id")?;
    let owner_type = owner_type(arguments)?;
    let owner_id = required_id(arguments, "owner_id")?;
    let attachment_id = required_id(arguments, "attachment_id")?;
    let member = require_member(project_id, user.id).await?;
    if owner_type == "context" && member.role != ProjectRole::Administrator.as_str() {
        return Err(TaskboardError::unauthorized());
    }
    validate_owner(project_id, owner_type, owner_id).await?;
    let (storage_path, thumbnail_path) = if owner_type == "context" {
        let file = ProjectContextAttachment::query()
            .filter(
                ProjectContextAttachment::context_card_id.eq(owner_id) & ProjectContextAttachment::id.eq(attachment_id),
            )
            .first()
            .await?
            .ok_or_else(TaskboardError::not_found)?;
        let values = (file.storage_path.clone(), file.thumbnail_path.clone());
        file.delete().await?;
        values
    } else {
        let file = ProjectTaskAttachment::query()
            .filter(ProjectTaskAttachment::task_id.eq(owner_id) & ProjectTaskAttachment::id.eq(attachment_id))
            .first()
            .await?
            .ok_or_else(TaskboardError::not_found)?;
        let values = (file.storage_path.clone(), file.thumbnail_path.clone());
        file.delete().await?;
        values
    };
    project_attachments::delete_files(&storage_path, thumbnail_path.as_deref()).await;
    update_owner_editor(owner_type, owner_id, user.id).await?;
    touch_project(project_id).await?;
    Ok(json!({ "attachment_id": attachment_id, "removed": true }))
}

async fn task_in_project(project_id: i64, task_id: i64) -> TaskboardResult<ProjectTask> {
    ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project_id) & ProjectTask::id.eq(task_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)
}

async fn task_data(task: &ProjectTask) -> TaskboardResult<Value> {
    let column = ProjectColumn::query()
        .filter(ProjectColumn::id.eq(task.column_id) & ProjectColumn::project_id.eq(task.project_id))
        .first()
        .await?
        .ok_or_else(TaskboardError::not_found)?;
    let creator = user_summary(task.created_by).await?;
    let editor = user_summary(task.edited_by).await?;
    let assignee = match task.assigned_to {
        Some(id) => Some(user_summary(id).await?),
        None => None,
    };
    let comments = ProjectTaskComment::query()
        .filter(ProjectTaskComment::task_id.eq(task.id))
        .order_by(ProjectTaskComment::id.desc())
        .limit(1)
        .get()
        .await?;
    let attachment_count = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task.id))
        .count()
        .await?;
    let attachment_rows = ProjectTaskAttachment::query()
        .filter(ProjectTaskAttachment::task_id.eq(task.id))
        .order_by(ProjectTaskAttachment::id)
        .limit(MAX_PAGE_SIZE as u64)
        .get()
        .await?;
    let last_comment = match comments.first() {
        Some(comment) => Some(json!({ "id": comment.id, "body": comment.body, "created_at": comment.created_at })),
        None => None,
    };
    Ok(json!({
        "kind": "task", "id": task.id, "project_id": task.project_id,
        "column": column_data(&column), "title": task.title, "description": task.description,
        "priority": task.priority, "creator": creator, "assignee": assignee, "editor": editor,
        "created_at": task.created_at, "updated_at": task.updated_at,
        "comment_count": ProjectTaskComment::query().filter(ProjectTaskComment::task_id.eq(task.id)).count().await?,
        "last_comment": last_comment,
        "attachments": attachment_rows.iter().map(attachment_data).collect::<Vec<_>>(),
        "attachment_count": attachment_count,
        "attachments_page_available": attachment_count > attachment_rows.len() as u64
    }))
}

async fn context_data(card: &ProjectContextCard, project_id: i64) -> TaskboardResult<Value> {
    let links = ProjectContextLink::query()
        .filter(ProjectContextLink::context_card_id.eq(card.id))
        .order_by(ProjectContextLink::position)
        .order_by(ProjectContextLink::id)
        .get()
        .await?
        .iter()
        .map(|link| json!({ "id": link.id, "url": link.url, "position": link.position }))
        .collect::<Vec<_>>();
    let attachment_count = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(card.id))
        .count()
        .await?;
    let attachments = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(card.id))
        .order_by(ProjectContextAttachment::id)
        .limit(MAX_PAGE_SIZE as u64)
        .get()
        .await?
        .iter()
        .map(attachment_data)
        .collect::<Vec<_>>();
    Ok(json!({
        "kind": "context", "id": card.id, "project_id": project_id, "title": card.title, "body": card.body,
        "author": user_summary(card.created_by).await?, "editor": user_summary(card.edited_by).await?,
        "links": links, "attachments": attachments, "attachment_count": attachment_count,
        "attachments_page_available": attachment_count > attachments.len() as u64,
        "created_at": card.created_at, "updated_at": card.updated_at
    }))
}

async fn comment_data(comment: &ProjectTaskComment) -> TaskboardResult<Value> {
    Ok(json!({
        "id": comment.id, "task_id": comment.task_id, "author": user_summary(comment.author_id).await?,
        "body": comment.body, "created_at": comment.created_at, "updated_at": comment.updated_at
    }))
}

fn column_data(column: &ProjectColumn) -> Value {
    json!({ "id": column.id, "key": column_key(column), "name": column.name, "position": column.position, "is_builtin": column.is_builtin, "is_archived": column.is_archived })
}

fn attachment_data(file: &impl AttachmentFields) -> Value {
    json!({
        "id": file.id(), "original_name": file.original_name(), "content_type": file.content_type(),
        "size_bytes": file.size_bytes(), "has_preview": file.thumbnail_path().is_some(),
        "created_at": file.created_at(), "updated_at": file.updated_at()
    })
}

trait AttachmentFields {
    fn id(&self) -> i64;
    fn original_name(&self) -> &str;
    fn content_type(&self) -> &str;
    fn size_bytes(&self) -> i64;
    fn thumbnail_path(&self) -> Option<&str>;
    fn created_at(&self) -> laravel::time::Timestamp;
    fn updated_at(&self) -> laravel::time::Timestamp;
}

impl AttachmentFields for ProjectTaskAttachment {
    fn id(&self) -> i64 {
        self.id
    }
    fn original_name(&self) -> &str {
        &self.original_name
    }
    fn content_type(&self) -> &str {
        &self.content_type
    }
    fn size_bytes(&self) -> i64 {
        self.size_bytes
    }
    fn thumbnail_path(&self) -> Option<&str> {
        self.thumbnail_path.as_deref()
    }
    fn created_at(&self) -> laravel::time::Timestamp {
        self.created_at
    }
    fn updated_at(&self) -> laravel::time::Timestamp {
        self.updated_at
    }
}

impl AttachmentFields for ProjectContextAttachment {
    fn id(&self) -> i64 {
        self.id
    }
    fn original_name(&self) -> &str {
        &self.original_name
    }
    fn content_type(&self) -> &str {
        &self.content_type
    }
    fn size_bytes(&self) -> i64 {
        self.size_bytes
    }
    fn thumbnail_path(&self) -> Option<&str> {
        self.thumbnail_path.as_deref()
    }
    fn created_at(&self) -> laravel::time::Timestamp {
        self.created_at
    }
    fn updated_at(&self) -> laravel::time::Timestamp {
        self.updated_at
    }
}

fn priority(arguments: &Value, current: Option<&str>) -> TaskboardResult<TaskPriority> {
    let value = match arguments.get("priority") {
        None | Some(Value::Null) => current.unwrap_or("medium"),
        Some(Value::String(value)) => value,
        Some(_) => return Err(TaskboardError::validation("priority must be a string or null.")),
    };
    TaskPriority::parse(value)
        .ok_or_else(|| TaskboardError::validation("priority must be low, medium, top, or urgent."))
}

fn owner_type(arguments: &Value) -> TaskboardResult<&'static str> {
    match arguments.get("owner_type").and_then(Value::as_str) {
        Some("task") => Ok("task"),
        Some("context") => Ok("context"),
        _ => Err(TaskboardError::validation("owner_type must be task or context.")),
    }
}

async fn validate_owner(project_id: i64, owner_type: &str, owner_id: i64) -> TaskboardResult<()> {
    if owner_type == "task" {
        task_in_project(project_id, owner_id).await?;
    } else {
        ProjectContextCard::query()
            .filter(
                ProjectContextCard::project_id.eq(project_id)
                    & ProjectContextCard::id.eq(owner_id)
                    & ProjectContextCard::archived_at.is_null(),
            )
            .first()
            .await?
            .ok_or_else(TaskboardError::not_found)?;
    }
    Ok(())
}

async fn update_owner_editor(owner_type: &str, owner_id: i64, user_id: u64) -> TaskboardResult<()> {
    if owner_type == "task" {
        let mut task = ProjectTask::find_or_fail(owner_id).await?;
        update!(task {
            edited_by: user_id,
            updated_at: laravel::now().timestamp(),
        })
        .await?;
    } else {
        let mut card = ProjectContextCard::find_or_fail(owner_id).await?;
        update!(card {
            edited_by: user_id,
            updated_at: laravel::now().timestamp(),
        })
        .await?;
    }
    Ok(())
}

async fn validate_column_name(project_id: i64, name: &str, current_id: Option<i64>) -> TaskboardResult<()> {
    let name = name.trim();
    if name.is_empty() {
        return Err(TaskboardError::validation("Enter a column name."));
    }
    if ["Project", "To Do", "In Process", "Done"]
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(name))
    {
        return Err(TaskboardError::validation(
            "Choose a name that is not used by a built-in board column.",
        ));
    }
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project_id))
        .get()
        .await?;
    if columns
        .iter()
        .any(|column| Some(column.id) != current_id && column.name.eq_ignore_ascii_case(name))
    {
        return Err(TaskboardError::validation("A column with this name already exists."));
    }
    Ok(())
}

async fn read_attachment(path: &str) -> TaskboardResult<Vec<u8>> {
    let disk = storage::disk("local").map_err(|_| TaskboardError::server())?;
    let file = disk
        .read_stream(path)
        .await
        .map_err(|_| TaskboardError::new("storage_error", "The private attachment could not be read."))?;
    let mut bytes = Vec::new();
    let mut stream = file.stream;
    while let Some(chunk) = stream.next().await {
        let chunk =
            chunk.map_err(|_| TaskboardError::new("storage_error", "The private attachment could not be read."))?;
        bytes.extend_from_slice(&chunk);
        if bytes.len() > MAX_ATTACHMENT_BYTES {
            return Err(TaskboardError::new(
                "storage_error",
                "The attachment exceeds its configured size limit.",
            ));
        }
    }
    Ok(bytes)
}
