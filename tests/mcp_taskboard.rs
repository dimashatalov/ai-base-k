use std::io::Cursor;

use app::models::{
    Project, ProjectColumn, ProjectContextAttachment, ProjectContextCard, ProjectMember, ProjectRole, ProjectTask,
    ProjectTaskAttachment, ProjectTaskComment, User, UserRole,
};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use futures_util::TryStreamExt;
use image::{DynamicImage, ImageFormat};
use laravel::Application;
use laravel::auth::PersonalAccessToken;
use laravel::model::{create, update};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MCP_TOKEN: &str = "ai-base-k-taskboard-test-transport-token-with-more-than-32-bytes";

fn authenticated_app() -> Application {
    app::testing::configure()
        .with_env("MCP_ACCESS_TOKEN", MCP_TOKEN)
        .with_env("MCP_ALLOWED_ORIGINS", "http://localhost")
        .create()
}

#[laravel::test(app = authenticated_app)]
async fn taskboard_tokens_are_user_bound_scoped_and_revocable(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guest = User::factory().create().await?;

    app.get("/admin/mcp-tokens")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("McpTokens/Index")
        .has_count("tokens", 0);

    app.post("/admin/mcp-tokens")
        .acting_as(&user)
        .from("/admin/mcp-tokens")
        .form([("name", "Design agent")])
        .await
        .assert_redirect_to("/admin/mcp-tokens");

    let token = PersonalAccessToken::of(&user)
        .await?
        .pop()
        .expect("created TaskBoard token");
    assert!(token.can("taskboard:mcp"));
    assert!(!token.can("references:create"));
    assert!(PersonalAccessToken::of(&guest).await?.is_empty());

    app.delete(format!("/admin/mcp-tokens/{}", token.id))
        .acting_as(&guest)
        .await
        .assert_not_found();
    app.delete(format!("/admin/mcp-tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/mcp-tokens");
    assert!(PersonalAccessToken::of(&user).await?.is_empty());

    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn taskboard_mcp_rejects_malformed_column_and_priority_values_without_mutation(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_taskboard_token(&user).await?;
    app.post("/admin/projects")
        .acting_as(&user)
        .from("/admin/projects/create")
        .form([("name", "MCP validation project")])
        .await
        .assert_redirect();
    let project = Project::first_where(Project::name.eq("MCP validation project"))
        .await?
        .expect("project should be created");

    let existing = call_tool(
        &app,
        &token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Existing task", "priority": "top" }),
    )
    .await;
    assert_eq!(existing["result"]["isError"], false);
    let task_id = existing["result"]["structuredContent"]["id"].as_i64().expect("task id");
    let task_count = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project.id))
        .count()
        .await?;
    assert_eq!(task_count, 1);

    let malformed_filter = call_tool(
        &app,
        &token,
        "taskboard.tasks.list",
        json!({ "project_id": project.id, "column_key": 7 }),
    )
    .await;
    assert_eq!(malformed_filter["result"]["isError"], true);
    assert_eq!(
        malformed_filter["result"]["structuredContent"]["error"]["message"],
        "column_key must be a string."
    );
    assert!(malformed_filter["result"]["structuredContent"]["items"].is_null());

    let tool_list = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/list")
        .json(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }))
        .await;
    let tool_list: Value = tool_list.assert_ok().json();
    let tools = tool_list["result"]["tools"].as_array().expect("tool list");
    let schema = |name: &str| {
        &tools
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap_or_else(|| panic!("missing {name} tool"))["inputSchema"]["properties"]
    };
    assert_eq!(
        schema("taskboard.tasks.list")["column_key"]["type"],
        json!(["string", "null"])
    );
    assert_eq!(
        schema("taskboard.tasks.create")["column_key"]["type"],
        json!(["string", "null"])
    );
    assert_eq!(
        schema("taskboard.tasks.create")["priority"]["type"],
        json!(["string", "null"])
    );
    assert_eq!(
        schema("taskboard.tasks.update")["priority"]["type"],
        json!(["string", "null"])
    );
    assert_eq!(
        schema("taskboard.tasks.create")["priority"]["enum"],
        json!(["low", "medium", "top", "urgent", null])
    );

    let null_filter = call_tool(
        &app,
        &token,
        "taskboard.tasks.list",
        json!({ "project_id": project.id, "column_key": null }),
    )
    .await;
    assert_eq!(null_filter["result"]["isError"], false);
    assert_eq!(
        null_filter["result"]["structuredContent"]["items"]
            .as_array()
            .expect("task items")
            .len(),
        1
    );

    let malformed_column = call_tool(
        &app,
        &token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Must not be created", "column_key": 7 }),
    )
    .await;
    let malformed_priority = call_tool(
        &app,
        &token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Must not be created", "priority": 7 }),
    )
    .await;
    assert_eq!(malformed_column["result"]["isError"], true);
    assert_eq!(
        malformed_column["result"]["structuredContent"]["error"]["message"],
        "column_key must be a string."
    );
    assert_eq!(malformed_priority["result"]["isError"], true);
    assert_eq!(
        malformed_priority["result"]["structuredContent"]["error"]["message"],
        "priority must be a string or null."
    );
    let task_count_after_create_errors = ProjectTask::query()
        .filter(ProjectTask::project_id.eq(project.id))
        .count()
        .await?;
    assert_eq!(task_count_after_create_errors, task_count);

    let malformed_update = call_tool(
        &app,
        &token,
        "taskboard.tasks.update",
        json!({ "project_id": project.id, "task_id": task_id, "title": "Must not be updated", "priority": [] }),
    )
    .await;
    assert_eq!(malformed_update["result"]["isError"], true);
    assert_eq!(
        malformed_update["result"]["structuredContent"]["error"]["message"],
        "priority must be a string or null."
    );
    let unchanged = ProjectTask::find_or_fail(task_id).await?;
    assert_eq!(unchanged.title, "Existing task");
    assert_eq!(unchanged.priority, "top");

    let null_column_and_priority = call_tool(
        &app,
        &token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Nulls preserve defaults", "column_key": null, "priority": null }),
    )
    .await;
    assert_eq!(null_column_and_priority["result"]["isError"], false);
    assert_eq!(
        null_column_and_priority["result"]["structuredContent"]["column"]["key"],
        "to_do"
    );
    assert_eq!(
        null_column_and_priority["result"]["structuredContent"]["priority"],
        "medium"
    );

    let null_priority_update = call_tool(
        &app,
        &token,
        "taskboard.tasks.update",
        json!({ "project_id": project.id, "task_id": task_id, "priority": null }),
    )
    .await;
    assert_eq!(null_priority_update["result"]["structuredContent"]["priority"], "top");

    Ok(())
}

#[laravel::test(app = authenticated_app)]
async fn taskboard_mcp_enforces_membership_and_supports_project_task_lifecycle(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let mut outsider = User::factory().create().await?;
    update!(outsider {
        role: UserRole::Administrator.as_str()
    })
    .await?;
    let owner_token = issue_taskboard_token(&owner).await?;
    let member_token = issue_taskboard_token(&member).await?;
    let outsider_token = issue_taskboard_token(&outsider).await?;
    let wrong_scope = PersonalAccessToken::create(&outsider, "not taskboard")
        .scopes(["references:read"])
        .await?
        .plain_text()
        .to_owned();

    app.post("/admin/projects")
        .acting_as(&owner)
        .from("/admin/projects/create")
        .form([("name", "MCP TaskBoard project")])
        .await
        .assert_redirect();
    let project = Project::first_where(Project::name.eq("MCP TaskBoard project"))
        .await?
        .expect("project should be created");
    create!(ProjectMember {
        project_id: project.id,
        user_id: member.id,
        role: ProjectRole::Member.as_str(),
    })
    .await?;

    let listed = call_tool(&app, &owner_token, "taskboard.projects.list", json!({ "limit": 1 })).await;
    assert_eq!(listed["result"]["isError"], false);
    assert_eq!(listed["result"]["structuredContent"]["items"][0]["id"], project.id);

    let summary = call_tool(
        &app,
        &owner_token,
        "taskboard.projects.get",
        json!({ "project_id": project.id }),
    )
    .await;
    assert_eq!(summary["result"]["structuredContent"]["columns"][0]["key"], "project");
    assert_eq!(summary["result"]["structuredContent"]["columns"][1]["key"], "to_do");
    assert_eq!(
        summary["result"]["structuredContent"]["columns"][2]["key"],
        "in_process"
    );
    assert_eq!(summary["result"]["structuredContent"]["columns"][3]["key"], "done");

    let discovery = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "server/discover")
        .json(json!({ "jsonrpc": "2.0", "id": 2, "method": "server/discover" }))
        .await;
    let discovery: Value = discovery.assert_ok().json();
    assert!(
        discovery["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("read every page until has_more is false")
    );

    let initialize = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "initialize")
        .json(json!({
            "jsonrpc": "2.0", "id": 3, "method": "initialize",
            "params": { "protocolVersion": "2025-11-25" }
        }))
        .await;
    let initialize: Value = initialize.assert_ok().json();
    assert!(
        initialize["result"]["instructions"]
            .as_str()
            .unwrap()
            .contains("taskboard.context.list")
    );

    let tool_list = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/list")
        .json(json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/list" }))
        .await;
    let tool_list: Value = tool_list.assert_ok().json();
    let tools = tool_list["result"]["tools"].as_array().expect("tool list");
    assert!(tools.iter().any(|tool| {
        tool["name"] == "taskboard.tasks.create"
            && tool["description"]
                .as_str()
                .unwrap()
                .contains("read every page until has_more is false")
    }));

    let context = call_tool(
        &app,
        &owner_token,
        "taskboard.context.create",
        json!({ "project_id": project.id, "title": "Read first", "body": "This is project guidance.", "links": ["https://example.test/guide"] }),
    )
    .await;
    assert_eq!(context["result"]["isError"], false);
    let context_id = context["result"]["structuredContent"]["id"]
        .as_i64()
        .expect("context id");
    let second_context = call_tool(
        &app,
        &owner_token,
        "taskboard.context.create",
        json!({ "project_id": project.id, "title": "Second guide", "body": "Another instruction." }),
    )
    .await;
    assert_eq!(second_context["result"]["isError"], false);

    let first_page = call_tool(
        &app,
        &member_token,
        "taskboard.context.list",
        json!({ "project_id": project.id, "limit": 1 }),
    )
    .await;
    assert_eq!(first_page["result"]["structuredContent"]["items"][0]["kind"], "context");
    assert_eq!(first_page["result"]["structuredContent"]["has_more"], true);
    let cursor = first_page["result"]["structuredContent"]["next_cursor"]
        .as_str()
        .expect("context cursor");
    let second_page = call_tool(
        &app,
        &member_token,
        "taskboard.context.list",
        json!({ "project_id": project.id, "limit": 1, "cursor": cursor }),
    )
    .await;
    assert_eq!(second_page["result"]["structuredContent"]["has_more"], false);
    assert_eq!(
        second_page["result"]["structuredContent"]["items"][0]["title"],
        "Second guide"
    );

    let context_read = call_tool(
        &app,
        &member_token,
        "taskboard.context.get",
        json!({ "project_id": project.id, "context_card_id": context_id }),
    )
    .await;
    assert_eq!(
        context_read["result"]["structuredContent"]["body"],
        "This is project guidance."
    );
    let incomplete_context_update = call_tool(
        &app,
        &owner_token,
        "taskboard.context.update",
        json!({ "project_id": project.id, "context_card_id": context_id, "title": "Would discard body" }),
    )
    .await;
    assert_eq!(incomplete_context_update["result"]["isError"], true);
    assert_eq!(
        incomplete_context_update["result"]["structuredContent"]["error"]["code"],
        "validation"
    );
    let context_update = call_tool(
        &app,
        &owner_token,
        "taskboard.context.update",
        json!({ "project_id": project.id, "context_card_id": context_id, "title": "Read first, updated", "body": "Updated project guidance.", "links": ["https://example.test/updated"] }),
    )
    .await;
    assert_eq!(
        context_update["result"]["structuredContent"]["title"],
        "Read first, updated"
    );

    let member_context_edit = call_tool(
        &app,
        &member_token,
        "taskboard.context.create",
        json!({ "project_id": project.id, "title": "Denied", "body": "Members cannot edit context." }),
    )
    .await;
    assert_eq!(member_context_edit["result"]["isError"], true);
    assert_eq!(
        member_context_edit["result"]["structuredContent"]["error"]["code"],
        "unauthorized"
    );

    let custom = call_tool(
        &app,
        &owner_token,
        "taskboard.columns.create",
        json!({ "project_id": project.id, "name": "Review" }),
    )
    .await;
    let custom_key = custom["result"]["structuredContent"]["key"]
        .as_str()
        .expect("custom key")
        .to_owned();
    let renamed = call_tool(
        &app,
        &owner_token,
        "taskboard.columns.update",
        json!({ "project_id": project.id, "column_key": custom_key, "name": "Ready for review" }),
    )
    .await;
    assert_eq!(renamed["result"]["structuredContent"]["name"], "Ready for review");
    let second_column = call_tool(
        &app,
        &owner_token,
        "taskboard.columns.create",
        json!({ "project_id": project.id, "name": "Triage" }),
    )
    .await;
    let second_column_key = second_column["result"]["structuredContent"]["key"]
        .as_str()
        .expect("second custom key")
        .to_owned();
    let reorder = call_tool(
        &app,
        &owner_token,
        "taskboard.columns.reorder",
        json!({ "project_id": project.id, "column_key": second_column_key, "position": 4 }),
    )
    .await;
    assert_eq!(reorder["result"]["isError"], false);

    let columns_page = call_tool(
        &app,
        &member_token,
        "taskboard.columns.list",
        json!({ "project_id": project.id, "limit": 1 }),
    )
    .await;
    assert_eq!(columns_page["result"]["structuredContent"]["has_more"], true);
    let column_cursor = columns_page["result"]["structuredContent"]["next_cursor"]
        .as_str()
        .expect("column cursor");
    let columns_next = call_tool(
        &app,
        &member_token,
        "taskboard.columns.list",
        json!({ "project_id": project.id, "limit": 1, "cursor": column_cursor }),
    )
    .await;
    assert_eq!(
        columns_next["result"]["structuredContent"]["items"]
            .as_array()
            .expect("column items")
            .len(),
        1
    );

    let task = call_tool(
        &app,
        &member_token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Prepare a board review", "description": "Check the latest layout.", "column_key": custom_key, "priority": "top", "assignee_user_id": owner.id }),
    )
    .await;
    assert_eq!(task["result"]["isError"], false);
    let task_id = task["result"]["structuredContent"]["id"].as_i64().expect("task id");
    assert_eq!(task["result"]["structuredContent"]["kind"], "task");
    let task_read = call_tool(
        &app,
        &owner_token,
        "taskboard.tasks.get",
        json!({ "project_id": project.id, "task_id": task_id }),
    )
    .await;
    assert_eq!(task_read["result"]["structuredContent"]["kind"], "task");
    let task_page = call_tool(
        &app,
        &member_token,
        "taskboard.tasks.list",
        json!({ "project_id": project.id, "limit": 1 }),
    )
    .await;
    assert_eq!(task_page["result"]["structuredContent"]["items"][0]["kind"], "task");

    let updated = call_tool(
        &app,
        &member_token,
        "taskboard.tasks.update",
        json!({ "project_id": project.id, "task_id": task_id, "title": "Review the updated board", "priority": "urgent", "assignee_user_id": null }),
    )
    .await;
    assert_eq!(
        updated["result"]["structuredContent"]["title"],
        "Review the updated board"
    );
    assert_eq!(updated["result"]["structuredContent"]["assignee"], Value::Null);

    let moved = call_tool(
        &app,
        &member_token,
        "taskboard.tasks.move",
        json!({ "project_id": project.id, "task_id": task_id, "column_key": "done" }),
    )
    .await;
    assert_eq!(moved["result"]["structuredContent"]["column"]["key"], "done");

    let comment = call_tool(
        &app,
        &member_token,
        "taskboard.comments.create",
        json!({ "project_id": project.id, "task_id": task_id, "body": "I reviewed this." }),
    )
    .await;
    let comment_id = comment["result"]["structuredContent"]["id"]
        .as_i64()
        .expect("comment id");
    let comments = call_tool(
        &app,
        &owner_token,
        "taskboard.comments.list",
        json!({ "project_id": project.id, "task_id": task_id, "limit": 1 }),
    )
    .await;
    assert_eq!(
        comments["result"]["structuredContent"]["items"][0]["body"],
        "I reviewed this."
    );
    let edited_comment = call_tool(
        &app,
        &member_token,
        "taskboard.comments.update",
        json!({ "project_id": project.id, "task_id": task_id, "comment_id": comment_id, "body": "Review complete." }),
    )
    .await;
    assert_eq!(
        edited_comment["result"]["structuredContent"]["body"],
        "Review complete."
    );

    let image_base64 = encoded_png();
    for (extension, content_type, format) in [
        ("png", "image/png", ImageFormat::Png),
        ("jpg", "image/jpeg", ImageFormat::Jpeg),
        ("webp", "image/webp", ImageFormat::WebP),
        ("gif", "image/gif", ImageFormat::Gif),
    ] {
        let accepted_name = format!("accepted.{extension}");
        let accepted_image = call_tool(
            &app,
            &member_token,
            "taskboard.attachments.upload",
            json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "file_name": accepted_name, "content_type": content_type, "content_base64": encoded_image_with_dimensions(4, 4, format) }),
        )
        .await;
        assert_eq!(accepted_image["result"]["isError"], false, "{accepted_name}");
        let accepted_id = accepted_image["result"]["structuredContent"]["attachment"]["id"]
            .as_i64()
            .expect("accepted attachment id");
        let stored = ProjectTaskAttachment::find_or_fail(accepted_id).await?;
        assert_eq!(stored.content_type, content_type);
        disk.assert_exists(&stored.storage_path).await;

        let removed = call_tool(
            &app,
            &member_token,
            "taskboard.attachments.remove",
            json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "attachment_id": accepted_id }),
        )
        .await;
        assert_eq!(removed["result"]["structuredContent"]["removed"], true);
        disk.assert_missing(&stored.storage_path).await;
        if let Some(thumbnail_path) = stored.thumbnail_path.as_deref() {
            disk.assert_missing(thumbnail_path).await;
        }

        for (width, height) in [(8193, 1), (4000, 3001)] {
            let file_name = format!("oversized-{width}-{height}.{extension}");
            let oversized_image = call_tool(
                &app,
                &member_token,
                "taskboard.attachments.upload",
                json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "file_name": file_name, "content_type": content_type, "content_base64": encoded_image_with_dimensions(width, height, format) }),
            )
            .await;
            assert_eq!(oversized_image["result"]["isError"], true, "{file_name}");
            assert_eq!(
                oversized_image["result"]["structuredContent"]["error"]["message"],
                "Images must be at most 8192 pixels per side and 12 megapixels.",
                "{file_name}"
            );
            assert_eq!(
                ProjectTaskAttachment::query()
                    .filter(ProjectTaskAttachment::task_id.eq(task_id))
                    .count()
                    .await?,
                0,
                "{file_name} must not create an attachment"
            );
            assert!(
                disk.all_files("project-attachments")
                    .try_collect::<Vec<_>>()
                    .await?
                    .is_empty(),
                "{file_name} must not create stored files"
            );
        }
    }
    let unsupported_upload = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.upload",
        json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "file_name": "run.sh", "content_type": "application/octet-stream", "content_base64": STANDARD.encode("#!/bin/sh\\ntrue") }),
    )
    .await;
    assert_eq!(unsupported_upload["result"]["isError"], true);
    assert_eq!(
        unsupported_upload["result"]["structuredContent"]["error"]["code"],
        "validation"
    );
    let uploaded = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.upload",
        json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "file_name": "layout.png", "content_type": "image/png", "content_base64": image_base64 }),
    )
    .await;
    assert_eq!(uploaded["result"]["isError"], false);
    let attachment_id = uploaded["result"]["structuredContent"]["attachment"]["id"]
        .as_i64()
        .expect("attachment id");
    let stored_attachment = ProjectTaskAttachment::find_or_fail(attachment_id).await?;
    disk.assert_exists(&stored_attachment.storage_path).await;
    let attachment_page = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.list",
        json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "limit": 1 }),
    )
    .await;
    assert_eq!(
        attachment_page["result"]["structuredContent"]["items"][0]["id"],
        attachment_id
    );

    let downloaded = call_tool(
        &app,
        &owner_token,
        "taskboard.attachments.get",
        json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "attachment_id": attachment_id }),
    )
    .await;
    assert_eq!(downloaded["result"]["isError"], false);
    let original = STANDARD
        .decode(
            downloaded["result"]["structuredContent"]["original_base64"]
                .as_str()
                .expect("original bytes"),
        )
        .expect("valid base64 attachment");
    assert_eq!(original, STANDARD.decode(&image_base64).expect("valid fixture bytes"));
    assert!(downloaded["result"]["structuredContent"]["preview_base64"].is_string());

    let removed = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.remove",
        json!({ "project_id": project.id, "owner_type": "task", "owner_id": task_id, "attachment_id": attachment_id }),
    )
    .await;
    assert_eq!(removed["result"]["structuredContent"]["removed"], true);
    disk.assert_missing(&stored_attachment.storage_path).await;

    let context_upload = call_tool(
        &app,
        &owner_token,
        "taskboard.attachments.upload",
        json!({ "project_id": project.id, "owner_type": "context", "owner_id": context_id, "file_name": "guide.txt", "content_type": "text/plain", "content_base64": STANDARD.encode("Read every Project card first.") }),
    )
    .await;
    let context_attachment_id = context_upload["result"]["structuredContent"]["attachment"]["id"]
        .as_i64()
        .expect("context attachment id");
    let context_download = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.get",
        json!({ "project_id": project.id, "owner_type": "context", "owner_id": context_id, "attachment_id": context_attachment_id }),
    )
    .await;
    let context_bytes = STANDARD
        .decode(
            context_download["result"]["structuredContent"]["original_base64"]
                .as_str()
                .expect("context file bytes"),
        )
        .expect("valid base64 context file");
    assert_eq!(context_bytes, b"Read every Project card first.");
    let member_context_remove = call_tool(
        &app,
        &member_token,
        "taskboard.attachments.remove",
        json!({ "project_id": project.id, "owner_type": "context", "owner_id": context_id, "attachment_id": context_attachment_id }),
    )
    .await;
    assert_eq!(
        member_context_remove["result"]["structuredContent"]["error"]["code"],
        "unauthorized"
    );
    call_tool(
        &app,
        &owner_token,
        "taskboard.attachments.remove",
        json!({ "project_id": project.id, "owner_type": "context", "owner_id": context_id, "attachment_id": context_attachment_id }),
    )
    .await;

    let archived_column = call_tool(
        &app,
        &owner_token,
        "taskboard.tasks.create",
        json!({ "project_id": project.id, "title": "Move before archive", "column_key": second_column_key }),
    )
    .await;
    assert_eq!(archived_column["result"]["isError"], false);
    let archived = call_tool(
        &app,
        &owner_token,
        "taskboard.columns.archive",
        json!({ "project_id": project.id, "column_key": second_column_key, "destination_column_key": "done" }),
    )
    .await;
    assert_eq!(archived["result"]["structuredContent"]["moved_task_count"], 1);

    call_tool(
        &app,
        &member_token,
        "taskboard.comments.delete",
        json!({ "project_id": project.id, "task_id": task_id, "comment_id": comment_id }),
    )
    .await;
    let deleted = call_tool(
        &app,
        &member_token,
        "taskboard.tasks.delete",
        json!({ "project_id": project.id, "task_id": task_id }),
    )
    .await;
    assert_eq!(deleted["result"]["structuredContent"]["deleted"], true);
    assert!(ProjectTask::find(task_id).await?.is_none());
    assert!(ProjectTaskComment::find(comment_id).await?.is_none());

    let archived_context = call_tool(
        &app,
        &owner_token,
        "taskboard.context.archive",
        json!({ "project_id": project.id, "context_card_id": context_id }),
    )
    .await;
    assert_eq!(archived_context["result"]["structuredContent"]["archived"], true);
    assert!(ProjectContextCard::find(context_id).await?.is_some());

    let outside_project = call_tool(
        &app,
        &outsider_token,
        "taskboard.projects.get",
        json!({ "project_id": project.id }),
    )
    .await;
    assert_eq!(
        outside_project["result"]["structuredContent"]["error"]["code"],
        "unauthorized"
    );
    let missing_scope = call_tool(
        &app,
        &wrong_scope,
        "taskboard.projects.get",
        json!({ "project_id": project.id }),
    )
    .await;
    assert_eq!(
        missing_scope["result"]["structuredContent"]["error"]["code"],
        "unauthorized"
    );
    let system_admin_without_membership = call_tool(&app, &outsider_token, "taskboard.projects.list", json!({})).await;
    assert!(
        system_admin_without_membership["result"]["structuredContent"]["items"]
            .as_array()
            .expect("project list")
            .is_empty()
    );
    let catalog_access = call_tool(
        &app,
        &owner_token,
        "references.search",
        json!({ "query": "should be denied" }),
    )
    .await;
    assert_eq!(catalog_access["result"]["isError"], true);
    assert_eq!(
        catalog_access["result"]["structuredContent"]["error"]["code"],
        "unauthorized"
    );

    let global_access = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "taskboard.projects.get")
        .json(json!({
            "jsonrpc": "2.0", "id": 88, "method": "tools/call",
            "params": { "name": "taskboard.projects.get", "arguments": { "project_id": project.id }, "_meta": modern_meta() }
        }))
        .await;
    global_access
        .assert_ok()
        .assert_json_path("result.isError", true)
        .assert_json_path("result.structuredContent.error.code", "unauthorized");

    let context_row = ProjectContextAttachment::query()
        .filter(ProjectContextAttachment::context_card_id.eq(context_id))
        .first()
        .await?;
    assert!(context_row.is_none());
    let columns = ProjectColumn::query()
        .filter(ProjectColumn::project_id.eq(project.id))
        .get()
        .await?;
    assert!(columns.iter().any(|column| column.is_archived));

    Ok(())
}

async fn issue_taskboard_token(user: &User) -> laravel::Result<String> {
    Ok(PersonalAccessToken::create(user, "TaskBoard test")
        .scopes(["taskboard:mcp"])
        .await?
        .plain_text()
        .to_owned())
}

async fn call_tool(app: &Application, token: &str, name: &str, arguments: Value) -> Value {
    let response = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {token}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", name)
        .json(json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": arguments, "_meta": modern_meta() }
        }))
        .await;
    response.assert_ok();
    response.json()
}

fn encoded_png() -> String {
    encoded_png_with_dimensions(4, 4)
}

fn encoded_png_with_dimensions(width: u32, height: u32) -> String {
    encoded_image_with_dimensions(width, height, ImageFormat::Png)
}

fn encoded_image_with_dimensions(width: u32, height: u32, format: ImageFormat) -> String {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::new_rgb8(width, height)
        .write_to(&mut bytes, format)
        .expect("image fixture should encode");
    STANDARD.encode(bytes.into_inner())
}

fn modern_meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "ai-base-k-taskboard-tests", "version": "0.1.0" }
    })
}
