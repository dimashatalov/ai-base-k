use laravel::db::Vector;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Reference;

#[model(table = "reference_embeddings")]
pub struct ReferenceEmbedding {
    pub id: i64,
    pub reference_id: i64,
    pub content: String,
    pub embedding: Vector,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub reference: BelongsTo<Reference>,
}
