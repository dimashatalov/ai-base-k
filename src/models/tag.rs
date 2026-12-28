use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Reference;

#[model]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "reference_tag",
        foreign_join_key = "tag_id",
        related_join_key = "reference_id"
    )]
    pub references: BelongsToMany<Reference>,
}
