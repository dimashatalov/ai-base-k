use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("project_context_links", |table| {
            table.id();
            table
                .foreign_id("context_card_id")
                .references("project_context_cards")
                .cascade_on_delete();
            table.string("url").length(2048);
            table.integer("position");
            table.timestamps();
            table.index(["context_card_id", "position"]);
        })
        .await?;

    tx.schema()
        .create("project_context_attachments", |table| {
            table.id();
            table
                .foreign_id("context_card_id")
                .references("project_context_cards")
                .cascade_on_delete();
            table.foreign_id("uploaded_by").references("users");
            table.string("original_name").length(255);
            table.string("storage_path");
            table.string("thumbnail_path").nullable();
            table.string("content_type").length(120);
            table.big_integer("size_bytes");
            table.timestamps();
            table.index(["context_card_id", "created_at"]);
        })
        .await
}
