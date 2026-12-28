use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // These vectors are derived data; reference records remain canonical and are reindexed separately.
    tx.schema().drop("reference_embeddings").await?;

    if tx.driver() == Driver::Postgres {
        tx.schema().ensure_vector_extension().await?;
    }

    tx.schema()
        .create("reference_embeddings", |table| {
            table.id();
            table
                .foreign_id("reference_id")
                .references("library_references")
                .cascade_on_delete();
            table.text("content");
            table.vector("embedding", 768).index();
            table.timestamps();
            table.unique(["reference_id"]);
        })
        .await
}
