use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("library_references", |table| {
            table.id();
            table.string("title").length(200);
            table.text("description").nullable();
            table.text("notes").nullable();
            table.text("source").nullable();
            table.string("attribution").nullable();
            table.string("original_path");
            table.string("thumbnail_path");
            table.string("image_content_type");
            table.big_integer("image_size_bytes");
            table.big_integer("image_width");
            table.big_integer("image_height");
            table.timestamps();
            table.index(["updated_at", "id"]);
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.string("name").length(120);
            table.string("slug").unique();
            table.foreign_id("parent_id").nullable().references("categories").null_on_delete();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("name").length(80);
            table.string("slug").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("reference_category", |table| {
            table.foreign_id("reference_id").references("library_references").cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.unique(["reference_id", "category_id"]);
        })
        .await?;

    tx.schema()
        .create("reference_tag", |table| {
            table.foreign_id("reference_id").references("library_references").cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.unique(["reference_id", "tag_id"]);
        })
        .await
}
