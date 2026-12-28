use laravel::db::{Driver, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
            table.vector("embedding", 1536).index();
            table.timestamps();
            table.unique(["reference_id"]);
        })
        .await
}
