use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::{Category, Tag};

#[model(table = "library_references")]
pub struct Reference {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub source: Option<String>,
    pub attribution: Option<String>,
    pub original_path: String,
    pub thumbnail_path: String,
    pub image_content_type: String,
    pub image_size_bytes: i64,
    pub image_width: i64,
    pub image_height: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many(
        table = "reference_category",
        foreign_join_key = "reference_id",
        related_join_key = "category_id"
    )]
    pub categories: BelongsToMany<Category>,
    #[belongs_to_many(
        table = "reference_tag",
        foreign_join_key = "reference_id",
        related_join_key = "tag_id"
    )]
    pub tags: BelongsToMany<Tag>,
}
