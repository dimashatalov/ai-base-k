use laravel::console::{Console, command};

use crate::actions::reference_embeddings;
use crate::models::Reference;

/// Build missing reference vectors with the configured embedding provider.
#[command("references:embeddings:reindex")]
pub async fn reindex_reference_embeddings(console: &mut Console) -> laravel::Result<()> {
    console.info("Building reference embeddings with the configured provider...");

    let mut last_id = 0;
    let mut processed = 0;

    loop {
        let references = Reference::query()
            .filter(Reference::id.gt(last_id))
            .order_by(Reference::id)
            .limit(100)
            .get()
            .await?;

        if references.is_empty() {
            break;
        }

        for reference in references {
            if let Err(error) = reference_embeddings::sync(reference.id).await {
                console.error(format!("Could not index reference {}.", reference.id));
                return Err(error);
            }

            last_id = reference.id;
            processed += 1;
        }
    }

    console.success(format!("Processed {processed} references."));

    Ok(())
}
