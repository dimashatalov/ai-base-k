mod references;
mod taskboard;
mod taxonomy;

use serde_json::{Value, json};

use crate::models::User;

pub(crate) struct ToolResult {
    pub(crate) structured_content: Value,
    pub(crate) content: Vec<Value>,
    pub(crate) is_error: bool,
}

impl ToolResult {
    pub(crate) fn json(value: Value) -> Self {
        Self {
            content: vec![json!({ "type": "text", "text": value.to_string() })],
            structured_content: value,
            is_error: false,
        }
    }

    pub(crate) fn error(code: &str, message: &str) -> Self {
        Self {
            content: vec![json!({ "type": "text", "text": message })],
            structured_content: json!({ "error": { "code": code, "message": message } }),
            is_error: true,
        }
    }
}

pub(crate) fn known_tool(name: &str) -> bool {
    matches!(
        name,
        "references.search"
            | "references.get"
            | "references.create"
            | "references.update"
            | "references.delete"
            | "references.image"
            | "references.reindex"
            | "categories.manage"
            | "tags.manage"
    ) || taskboard::known_tool(name)
}

pub(crate) async fn call_tool(
    name: &str,
    arguments: Value,
    user: Option<&User>,
    taskboard_scope: bool,
) -> Result<ToolResult, String> {
    if taskboard::known_tool(name) {
        return Ok(taskboard::call(name, arguments, user, taskboard_scope).await);
    }
    if user.is_some() {
        return Ok(ToolResult::error(
            "unauthorized",
            "User-bound MCP tokens in this application are limited to TaskBoard tools.",
        ));
    }

    let value = match name {
        "references.search" => references::search(arguments).await?,
        "references.get" => references::get(arguments).await?,
        "references.create" => references::create(arguments).await?,
        "references.update" => references::update(arguments).await?,
        "references.delete" => references::delete(arguments).await?,
        "references.image" => return references::image(arguments).await,
        "references.reindex" => references::reindex(arguments).await?,
        "categories.manage" => taxonomy::manage_category(arguments).await?,
        "tags.manage" => taxonomy::manage_tag(arguments).await?,
        _ => return Err("Unknown tool.".into()),
    };

    Ok(ToolResult::json(value))
}

pub(crate) fn tools() -> Vec<Value> {
    let mut tools = vec![
        tool(
            "references.search",
            "Search references by exact text and semantic similarity, with category, tag, source, and image-type filters.",
            json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "maxLength": 2000 },
                    "category_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "tag_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "source": { "type": "string", "maxLength": 2000 },
                    "content_type": { "type": "string", "maxLength": 100 },
                    "semantic": { "type": "boolean" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
                },
                "required": ["query"]
            }),
        ),
        tool(
            "references.get",
            "Read a reference with its categories, tags, provenance, image metadata, and full original-image URL.",
            id_schema(),
        ),
        tool(
            "references.create",
            "Create a reference with a base64-encoded original image, category and tag associations, and provenance.",
            json!({
                "type": "object",
                "properties": {
                    "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                    "description": { "type": ["string", "null"], "maxLength": 10000 },
                    "notes": { "type": ["string", "null"], "maxLength": 20000 },
                    "source": { "type": ["string", "null"], "maxLength": 2000 },
                    "attribution": { "type": ["string", "null"], "maxLength": 255 },
                    "category_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "tag_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "image_base64": { "type": "string", "description": "Base64 image bytes, optionally prefixed with a data URL." }
                },
                "required": ["title", "image_base64"]
            }),
        ),
        tool(
            "references.update",
            "Update reference details and associations; replace its original image by supplying image_base64.",
            json!({
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "minimum": 1 },
                    "title": { "type": "string", "minLength": 1, "maxLength": 200 },
                    "description": { "type": ["string", "null"], "maxLength": 10000 },
                    "notes": { "type": ["string", "null"], "maxLength": 20000 },
                    "source": { "type": ["string", "null"], "maxLength": 2000 },
                    "attribution": { "type": ["string", "null"], "maxLength": 255 },
                    "category_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "tag_ids": { "type": "array", "items": { "type": "integer", "minimum": 1 } },
                    "image_base64": { "type": "string", "description": "Optional replacement image bytes in base64 or a data URL." }
                },
                "required": ["id"]
            }),
        ),
        tool(
            "references.delete",
            "Delete a reference and its stored image files.",
            id_schema(),
        ),
        tool(
            "references.image",
            "Return the authoritative original image, never its listing thumbnail.",
            id_schema(),
        ),
        tool(
            "references.reindex",
            "Generate or refresh a reference's replaceable semantic vector index.",
            id_schema(),
        ),
        tool(
            "categories.manage",
            "Create, rename, reparent, or delete a nested category.",
            json!({
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["create", "update", "delete"] },
                    "id": { "type": "integer", "minimum": 1 },
                    "name": { "type": "string", "minLength": 1, "maxLength": 120 },
                    "parent_id": { "type": ["integer", "null"], "minimum": 1 }
                },
                "required": ["action"]
            }),
        ),
        tool(
            "tags.manage",
            "Create, rename, or delete a tag.",
            json!({
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["create", "update", "delete"] },
                    "id": { "type": "integer", "minimum": 1 },
                    "name": { "type": "string", "minLength": 1, "maxLength": 80 }
                },
                "required": ["action"]
            }),
        ),
    ];
    tools.extend(taskboard::tools());
    tools
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({ "name": name, "description": description, "inputSchema": input_schema })
}

fn id_schema() -> Value {
    json!({
        "type": "object",
        "properties": { "id": { "type": "integer", "minimum": 1 } },
        "required": ["id"]
    })
}
