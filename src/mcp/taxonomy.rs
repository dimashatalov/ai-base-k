use laravel::db::{self, col};
use laravel::model::{create, update};
use serde_json::{Value, json};

use crate::models::{Category, Tag};

pub(crate) async fn manage_category(arguments: Value) -> Result<Value, String> {
    let action = string(&arguments, "action")?;
    match action.as_str() {
        "create" => {
            let name = normalized_name(&arguments, "name", 120)?;
            let parent_id = optional_id(&arguments, "parent_id")?;
            validate_parent(parent_id, None).await?;
            let slug = slugify(&name);
            validate_slug(&slug, None, true).await?;
            let category = create!(Category { name, slug, parent_id })
                .await
                .map_err(|_| "Could not create the category.".to_owned())?;
            Ok(
                json!({ "category": { "id": category.id, "name": category.name, "slug": category.slug, "parent_id": category.parent_id } }),
            )
        }
        "update" => {
            let id = id(&arguments)?;
            let name = normalized_name(&arguments, "name", 120)?;
            let affected_categories = descendant_ids(id).await?;
            let mut category = Category::find_or_fail(id)
                .await
                .map_err(|_| "The category was not found.".to_owned())?;
            let slug = slugify(&name);
            validate_slug(&slug, Some(id), true).await?;
            if arguments.get("parent_id").is_some() {
                let parent_id = optional_id(&arguments, "parent_id")?;
                validate_parent(parent_id, Some(id)).await?;
                update!(category { name, slug, parent_id })
                    .await
                    .map_err(|_| "Could not update the category.".to_owned())?;
            } else {
                update!(category { name, slug })
                    .await
                    .map_err(|_| "Could not update the category.".to_owned())?;
            }
            reindex_categories(&affected_categories).await?;
            Ok(
                json!({ "category": { "id": category.id, "name": category.name, "slug": category.slug, "parent_id": category.parent_id } }),
            )
        }
        "delete" => {
            let id = id(&arguments)?;
            let category = Category::find_or_fail(id)
                .await
                .map_err(|_| "The category was not found.".to_owned())?;
            let children = Category::query()
                .filter(Category::parent_id.eq(id))
                .count()
                .await
                .map_err(|_| "Could not check the category's children.".to_owned())?;
            if children > 0 {
                return Err("Move or delete child categories before deleting this category.".into());
            }
            let reference_ids: Vec<i64> = db::table("reference_category")
                .filter(col("category_id").eq(id))
                .pluck("reference_id")
                .await
                .map_err(|_| "Could not read the category's references.".to_owned())?;
            category
                .delete()
                .await
                .map_err(|_| "Could not delete the category.".to_owned())?;
            reindex_references(&reference_ids).await;
            Ok(json!({ "deleted": true, "id": id }))
        }
        _ => Err("Action must be create, update, or delete.".into()),
    }
}

pub(crate) async fn manage_tag(arguments: Value) -> Result<Value, String> {
    let action = string(&arguments, "action")?;
    match action.as_str() {
        "create" => {
            let name = normalized_name(&arguments, "name", 80)?;
            let slug = slugify(&name);
            validate_slug(&slug, None, false).await?;
            let tag = create!(Tag { name, slug })
                .await
                .map_err(|_| "Could not create the tag.".to_owned())?;
            Ok(json!({ "tag": { "id": tag.id, "name": tag.name, "slug": tag.slug } }))
        }
        "update" => {
            let id = id(&arguments)?;
            let name = normalized_name(&arguments, "name", 80)?;
            let reference_ids: Vec<i64> = db::table("reference_tag")
                .filter(col("tag_id").eq(id))
                .pluck("reference_id")
                .await
                .map_err(|_| "Could not read the tag's references.".to_owned())?;
            let mut tag = Tag::find_or_fail(id)
                .await
                .map_err(|_| "The tag was not found.".to_owned())?;
            let slug = slugify(&name);
            validate_slug(&slug, Some(id), false).await?;
            update!(tag { name, slug })
                .await
                .map_err(|_| "Could not update the tag.".to_owned())?;
            reindex_references(&reference_ids).await;
            Ok(json!({ "tag": { "id": tag.id, "name": tag.name, "slug": tag.slug } }))
        }
        "delete" => {
            let id = id(&arguments)?;
            let reference_ids: Vec<i64> = db::table("reference_tag")
                .filter(col("tag_id").eq(id))
                .pluck("reference_id")
                .await
                .map_err(|_| "Could not read the tag's references.".to_owned())?;
            Tag::find_or_fail(id)
                .await
                .map_err(|_| "The tag was not found.".to_owned())?
                .delete()
                .await
                .map_err(|_| "Could not delete the tag.".to_owned())?;
            reindex_references(&reference_ids).await;
            Ok(json!({ "deleted": true, "id": id }))
        }
        _ => Err("Action must be create, update, or delete.".into()),
    }
}

async fn descendant_ids(root_id: i64) -> Result<Vec<i64>, String> {
    let categories = Category::all()
        .await
        .map_err(|_| "Could not read the category tree.".to_owned())?;
    let mut ids = vec![root_id];
    let mut index = 0;
    while index < ids.len() {
        let parent_id = ids[index];
        for category in &categories {
            if category.parent_id == Some(parent_id) && !ids.contains(&category.id) {
                ids.push(category.id);
            }
        }
        index += 1;
    }
    Ok(ids)
}

async fn reindex_categories(category_ids: &[i64]) -> Result<(), String> {
    let reference_ids: Vec<i64> = db::table("reference_category")
        .filter(col("category_id").is_in(category_ids))
        .pluck("reference_id")
        .await
        .map_err(|_| "Could not read category references.".to_owned())?;
    reindex_references(&reference_ids).await;
    Ok(())
}

async fn reindex_references(reference_ids: &[i64]) {
    for reference_id in reference_ids {
        let _ = crate::actions::reference_embeddings::sync(*reference_id).await;
    }
}

async fn validate_parent(parent_id: Option<i64>, category_id: Option<i64>) -> Result<(), String> {
    let Some(parent_id) = parent_id else { return Ok(()) };
    let mut parent = Category::find(parent_id)
        .await
        .map_err(|_| "Could not validate the parent category.".to_owned())?
        .ok_or_else(|| "The parent category was not found.".to_owned())?;
    let mut visited = std::collections::HashSet::new();

    loop {
        if Some(parent.id) == category_id {
            return Err("A category cannot be nested beneath itself or one of its descendants.".into());
        }
        if !visited.insert(parent.id) {
            return Err("The category tree contains a cycle.".into());
        }
        let Some(next_id) = parent.parent_id else { return Ok(()) };
        let Some(next) = Category::find(next_id)
            .await
            .map_err(|_| "Could not validate the parent category.".to_owned())?
        else {
            return Ok(());
        };
        parent = next;
    }
}

async fn validate_slug(slug: &str, item_id: Option<i64>, category: bool) -> Result<(), String> {
    if slug.is_empty() {
        return Err("Enter a name with at least one letter or number.".into());
    }
    if category {
        if Category::first_where(Category::slug.eq(slug))
            .await
            .map_err(|_| "Could not check category names.".to_owned())?
            .is_some_and(|item| Some(item.id) != item_id)
        {
            return Err("A category with this name already exists.".into());
        }
    } else if Tag::first_where(Tag::slug.eq(slug))
        .await
        .map_err(|_| "Could not check tag names.".to_owned())?
        .is_some_and(|item| Some(item.id) != item_id)
    {
        return Err("A tag with this name already exists.".into());
    }
    Ok(())
}

fn normalized_name(arguments: &Value, key: &str, max_length: usize) -> Result<String, String> {
    let value = string(arguments, key)?.trim().to_owned();
    if value.is_empty() || value.chars().count() > max_length {
        return Err(format!("{key} must contain 1 to {max_length} characters."));
    }
    Ok(value)
}

fn string(arguments: &Value, key: &str) -> Result<String, String> {
    arguments
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{key} must be a string."))
}

fn id(arguments: &Value) -> Result<i64, String> {
    let id = arguments
        .get("id")
        .and_then(Value::as_i64)
        .filter(|id| *id > 0)
        .ok_or_else(|| "id must be a positive integer.".to_owned())?;
    Ok(id)
}

fn optional_id(arguments: &Value, key: &str) -> Result<Option<i64>, String> {
    match arguments.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_i64()
            .filter(|id| *id > 0)
            .map(Some)
            .ok_or_else(|| format!("{key} must be a positive integer or null.")),
    }
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut pending_separator = false;
    for character in value.trim().chars() {
        if character.is_alphanumeric() {
            if pending_separator && !slug.is_empty() {
                slug.push('-');
            }
            slug.extend(character.to_lowercase());
            pending_separator = false;
        } else {
            pending_separator = true;
        }
    }
    slug
}
