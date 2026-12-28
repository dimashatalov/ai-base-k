use laravel::model::{BelongsTo, BelongsToMany, HasMany, model};
use laravel::time::Timestamp;

use crate::models::Reference;

#[model]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub parent_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many(foreign_key = "parent_id")]
    pub children: HasMany<Category>,
    #[belongs_to_many(
        table = "reference_category",
        foreign_join_key = "category_id",
        related_join_key = "reference_id"
    )]
    pub references: BelongsToMany<Reference>,
}
