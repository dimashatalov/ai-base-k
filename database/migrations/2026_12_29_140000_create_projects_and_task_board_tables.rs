use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.string("name").length(160);
            table.foreign_id("created_by").references("users");
            table.timestamps();
            table.index(["created_by", "updated_at"]);
        })
        .await?;

    tx.schema()
        .create("project_members", |table| {
            table.id();
            table
                .foreign_id("project_id")
                .references("projects")
                .cascade_on_delete();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.string("role").length(24);
            table.timestamps();
            table.unique(["project_id", "user_id"]);
            table.index(["user_id", "project_id"]);
        })
        .await?;

    tx.schema()
        .create("project_invitations", |table| {
            table.id();
            table
                .foreign_id("project_id")
                .references("projects")
                .cascade_on_delete();
            table.string("email").length(255);
            table.string("role").length(24);
            table.string("token").length(64).unique();
            table.foreign_id("invited_by").references("users").cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamps();
            table.index(["project_id", "email"]);
        })
        .await?;

    tx.schema()
        .create("project_columns", |table| {
            table.id();
            table
                .foreign_id("project_id")
                .references("projects")
                .cascade_on_delete();
            table.string("name").length(120);
            table.integer("position");
            table.boolean("is_builtin").default(false);
            table.boolean("is_archived").default(false);
            table.timestamps();
            table.index(["project_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("project_context_cards", |table| {
            table.id();
            table
                .foreign_id("project_id")
                .references("projects")
                .cascade_on_delete();
            table.string("title").length(200);
            table.text("body");
            table.foreign_id("created_by").references("users");
            table.foreign_id("edited_by").references("users");
            table.timestamp("archived_at").nullable();
            table.timestamps();
            table.index(["project_id", "archived_at", "updated_at"]);
        })
        .await?;

    tx.schema()
        .create("project_tasks", |table| {
            table.id();
            table
                .foreign_id("project_id")
                .references("projects")
                .cascade_on_delete();
            table
                .foreign_id("column_id")
                .references("project_columns")
                .cascade_on_delete();
            table.string("title").length(200);
            table.text("description");
            table.foreign_id("created_by").references("users");
            table
                .foreign_id("assigned_to")
                .nullable()
                .references("users")
                .null_on_delete();
            table.foreign_id("edited_by").references("users");
            table.string("priority").length(24);
            table.timestamps();
            table.index(["project_id", "column_id", "updated_at"]);
        })
        .await?;

    tx.schema()
        .create("project_task_comments", |table| {
            table.id();
            table
                .foreign_id("task_id")
                .references("project_tasks")
                .cascade_on_delete();
            table.foreign_id("author_id").references("users");
            table.text("body");
            table.timestamps();
            table.index(["task_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("project_task_attachments", |table| {
            table.id();
            table
                .foreign_id("task_id")
                .references("project_tasks")
                .cascade_on_delete();
            table.foreign_id("uploaded_by").references("users");
            table.string("original_name").length(255);
            table.string("storage_path");
            table.string("thumbnail_path").nullable();
            table.string("content_type").length(120);
            table.big_integer("size_bytes");
            table.timestamps();
            table.index(["task_id", "created_at"]);
        })
        .await
}
