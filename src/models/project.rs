use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub created_by: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProjectMember {
    pub id: i64,
    pub project_id: i64,
    pub user_id: u64,
    pub role: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProjectInvitation {
    pub id: i64,
    pub project_id: i64,
    pub email: String,
    pub role: String,
    pub token: String,
    pub invited_by: u64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProjectColumn {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub position: i32,
    pub is_builtin: bool,
    #[default]
    pub is_archived: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ProjectContextCard {
    pub id: i64,
    pub project_id: i64,
    pub title: String,
    pub body: String,
    pub created_by: u64,
    pub edited_by: u64,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "project_context_links")]
pub struct ProjectContextLink {
    pub id: i64,
    pub context_card_id: i64,
    pub url: String,
    pub position: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "project_context_attachments")]
pub struct ProjectContextAttachment {
    pub id: i64,
    pub context_card_id: i64,
    pub uploaded_by: u64,
    pub original_name: String,
    pub storage_path: String,
    pub thumbnail_path: Option<String>,
    pub content_type: String,
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "project_tasks")]
pub struct ProjectTask {
    pub id: i64,
    pub project_id: i64,
    pub column_id: i64,
    pub title: String,
    pub description: String,
    pub created_by: u64,
    pub assigned_to: Option<u64>,
    pub edited_by: u64,
    pub priority: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "project_task_comments")]
pub struct ProjectTaskComment {
    pub id: i64,
    pub task_id: i64,
    pub author_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model(table = "project_task_attachments")]
pub struct ProjectTaskAttachment {
    pub id: i64,
    pub task_id: i64,
    pub uploaded_by: u64,
    pub original_name: String,
    pub storage_path: String,
    pub thumbnail_path: Option<String>,
    pub content_type: String,
    pub size_bytes: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectRole {
    Administrator,
    Member,
}

impl ProjectRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Administrator => "administrator",
            Self::Member => "member",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskPriority {
    Low,
    Medium,
    Top,
    Urgent,
}

impl TaskPriority {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "top" => Some(Self::Top),
            "urgent" => Some(Self::Urgent),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::Top => "top",
            Self::Urgent => "urgent",
        }
    }
}
