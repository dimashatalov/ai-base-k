use std::collections::HashSet;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::ai;
use laravel::db::{self, col};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::{reference_embeddings, reference_images};
use crate::mcp::ToolResult;
use crate::models::{Category, Reference, ReferenceEmbedding, Tag};

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_RESULTS: usize = 50;

pub(crate) async fn search(arguments: Value) -> Result<Value, String> {
    let query = optional_string(&arguments, "query", 2000)?.unwrap_or_default();
    let source = optional_string(&arguments, "source", 2000)?;
    let content_type = optional_string(&arguments, "content_type", 100)?;
    let category_ids = ids(&arguments, "category_ids")?;
    let tag_ids = ids(&arguments, "tag_ids")?;
    let semantic = arguments.get("semantic").and_then(Value::as_bool).unwrap_or(true);
    let limit = arguments
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(10)
        .clamp(1, MAX_RESULTS as u64);
    let allowed_ids = taxonomy_reference_ids(&category_ids, &tag_ids).await?;

    let mut exact_query = Reference::query();
    if !query.trim().is_empty() {
        exact_query = exact_query.filter(
            Reference::title.contains(&query)
                | Reference::description.contains(&query)
                | Reference::notes.contains(&query)
                | Reference::source.contains(&query)
                | Reference::attribution.contains(&query),
        );
    }
    if let Some(source) = source.as_deref() {
        exact_query = exact_query.filter(Reference::source.contains(source));
    }
    if let Some(content_type) = content_type.as_deref() {
        exact_query = exact_query.filter(Reference::image_content_type.eq(content_type));
    }
    if let Some(allowed_ids) = allowed_ids.as_ref() {
        exact_query = exact_query.filter(Reference::id.is_in(allowed_ids));
    }

    let exact = exact_query
        .with((Reference::categories, Reference::tags))
        .order_by(Reference::updated_at.desc())
        .order_by(Reference::id.desc())
        .limit(limit)
        .get()
        .await
        .map_err(|_| "Exact reference search failed.".to_owned())?;
    let exact_ids: HashSet<_> = exact.iter().map(|reference| reference.id).collect();
    let mut results = Vec::with_capacity(limit as usize);
    for reference in &exact {
        results.push(reference_data(reference, "exact").await?);
    }
    let mut semantic_status = if query.trim().is_empty() || !semantic {
        "not_requested"
    } else {
        "ready"
    };

    if semantic && !query.trim().is_empty() {
        let query_embedding = match ai::embed(format!("search_query: {}", query.trim()))
            .dimensions(reference_embeddings::EMBEDDING_DIMENSIONS)
            .for_query()
            .await
        {
            Ok(response) => response.embedding,
            Err(_) => {
                semantic_status = "unavailable";
                return Ok(json!({
                    "results": results,
                    "semantic_status": semantic_status,
                    "semantic_note": "Configure a reachable embedding provider and model to enable semantic search."
                }));
            }
        };

        let mut semantic_query =
            ReferenceEmbedding::query().similar_to(ReferenceEmbedding::embedding, &query_embedding, 0.3);
        if let Some(allowed_ids) = allowed_ids.as_ref() {
            if allowed_ids.is_empty() {
                return Ok(json!({ "results": results, "semantic_status": "ready" }));
            }
            semantic_query = semantic_query.filter(ReferenceEmbedding::reference_id.is_in(allowed_ids));
        }
        let candidates = semantic_query
            .limit(limit * 4)
            .get()
            .await
            .map_err(|_| "Semantic reference search failed.".to_owned())?;

        for candidate in candidates {
            if exact_ids.contains(&candidate.reference_id) {
                if let Some(result) = results.iter_mut().find(|result| result["id"] == candidate.reference_id) {
                    result["match"] = json!("exact_and_semantic");
                }
                continue;
            }
            if results.len() >= limit as usize {
                break;
            }
            let Some(reference) = Reference::query()
                .with((Reference::categories, Reference::tags))
                .find(candidate.reference_id)
                .await
                .map_err(|_| "Semantic reference search failed.".to_owned())?
            else {
                continue;
            };
            if !matches_metadata(&reference, source.as_deref(), content_type.as_deref()) {
                continue;
            }
            results.push(reference_data(&reference, "semantic").await?);
        }
    }

    Ok(json!({ "results": results, "semantic_status": semantic_status }))
}

pub(crate) async fn get(arguments: Value) -> Result<Value, String> {
    let id = id(&arguments)?;
    let reference = Reference::query()
        .with((Reference::categories, Reference::tags))
        .find(id)
        .await
        .map_err(|_| "Could not read the reference.".to_owned())?
        .ok_or_else(|| "The reference was not found.".to_owned())?;
    reference_data(&reference, "exact").await
}

pub(crate) async fn create(arguments: Value) -> Result<Value, String> {
    let title = required_string(&arguments, "title", 200)?;
    let description = optional_string(&arguments, "description", 10000)?;
    let notes = optional_string(&arguments, "notes", 20000)?;
    let source = optional_string(&arguments, "source", 2000)?;
    let attribution = optional_string(&arguments, "attribution", 255)?;
    let category_ids = ids(&arguments, "category_ids")?.unwrap_or_default();
    let tag_ids = ids(&arguments, "tag_ids")?.unwrap_or_default();
    validate_taxonomy(&category_ids, &tag_ids).await?;
    let bytes = decode_image(&arguments, "image_base64")?.ok_or_else(|| "image_base64 is required.".to_owned())?;
    let image = reference_images::store_bytes(bytes)
        .await
        .map_err(|_| "The original image could not be stored. Use a valid image under 10 MB.".to_owned())?;

    let reference = match create!(Reference {
        title,
        description,
        notes,
        source,
        attribution,
        original_path: image.original_path.clone(),
        thumbnail_path: image.thumbnail_path.clone(),
        image_content_type: image.content_type,
        image_size_bytes: image.size_bytes,
        image_width: image.width,
        image_height: image.height,
    })
    .await
    {
        Ok(reference) => reference,
        Err(_) => {
            reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
            return Err("Could not create the reference.".into());
        }
    };

    if reference.categories().sync(&category_ids).await.is_err() || reference.tags().sync(&tag_ids).await.is_err() {
        let _ = reference.delete().await;
        reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
        return Err("Could not save the reference's category or tag associations.".into());
    }
    let semantic_indexed = reference_embeddings::sync(reference.id).await.is_ok();
    let reference = Reference::query()
        .with((Reference::categories, Reference::tags))
        .find(reference.id)
        .await
        .map_err(|_| "Could not read the created reference.".to_owned())?
        .ok_or_else(|| "The created reference was not found.".to_owned())?;

    Ok(json!({ "reference": reference_data(&reference, "exact").await?, "semantic_indexed": semantic_indexed }))
}

pub(crate) async fn update(arguments: Value) -> Result<Value, String> {
    let id = id(&arguments)?;
    let mut reference = Reference::find_or_fail(id)
        .await
        .map_err(|_| "Could not read the reference.".to_owned())?;
    let title = optional_string(&arguments, "title", 200)?;
    let description = optional_field_string(&arguments, "description", 10000)?;
    let notes = optional_field_string(&arguments, "notes", 20000)?;
    let source = optional_field_string(&arguments, "source", 2000)?;
    let attribution = optional_field_string(&arguments, "attribution", 255)?;
    let category_ids = ids(&arguments, "category_ids")?;
    let tag_ids = ids(&arguments, "tag_ids")?;
    let replacement_bytes = decode_image(&arguments, "image_base64")?;
    if title.is_none()
        && description.is_none()
        && notes.is_none()
        && source.is_none()
        && attribution.is_none()
        && category_ids.is_none()
        && tag_ids.is_none()
        && replacement_bytes.is_none()
    {
        return Err("Provide at least one reference field to update.".into());
    }
    if let Some(category_ids) = category_ids.as_ref() {
        validate_taxonomy(category_ids, tag_ids.as_deref().unwrap_or(&[])).await?;
    } else if let Some(tag_ids) = tag_ids.as_ref() {
        validate_taxonomy(&[], tag_ids).await?;
    }

    if let Some(title) = title {
        update!(reference { title })
            .await
            .map_err(|_| "Could not update the reference.".to_owned())?;
    }
    if let Some(description) = description {
        update!(reference { description })
            .await
            .map_err(|_| "Could not update the reference.".to_owned())?;
    }
    if let Some(notes) = notes {
        update!(reference { notes })
            .await
            .map_err(|_| "Could not update the reference.".to_owned())?;
    }
    if let Some(source) = source {
        update!(reference { source })
            .await
            .map_err(|_| "Could not update the reference.".to_owned())?;
    }
    if let Some(attribution) = attribution {
        update!(reference { attribution })
            .await
            .map_err(|_| "Could not update the reference.".to_owned())?;
    }
    if let Some(category_ids) = category_ids {
        reference
            .categories()
            .sync(&category_ids)
            .await
            .map_err(|_| "Could not update the category associations.".to_owned())?;
    }
    if let Some(tag_ids) = tag_ids {
        reference
            .tags()
            .sync(&tag_ids)
            .await
            .map_err(|_| "Could not update the tag associations.".to_owned())?;
    }

    if let Some(bytes) = replacement_bytes {
        let image = reference_images::store_bytes(bytes)
            .await
            .map_err(|_| "The replacement image could not be stored. Use a valid image under 10 MB.".to_owned())?;
        let old_paths = (reference.original_path.clone(), reference.thumbnail_path.clone());
        if update!(reference {
            original_path: image.original_path.clone(),
            thumbnail_path: image.thumbnail_path.clone(),
            image_content_type: image.content_type,
            image_size_bytes: image.size_bytes,
            image_width: image.width,
            image_height: image.height,
        })
        .await
        .is_err()
        {
            reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
            return Err("Could not update the reference image metadata.".into());
        }
        reference_images::delete_files(&old_paths.0, &old_paths.1).await;
    }

    let semantic_indexed = reference_embeddings::sync(id).await.is_ok();
    let reference = Reference::query()
        .with((Reference::categories, Reference::tags))
        .find(id)
        .await
        .map_err(|_| "Could not read the updated reference.".to_owned())?
        .ok_or_else(|| "The reference was not found.".to_owned())?;

    Ok(json!({ "reference": reference_data(&reference, "exact").await?, "semantic_indexed": semantic_indexed }))
}

pub(crate) async fn delete(arguments: Value) -> Result<Value, String> {
    let id = id(&arguments)?;
    let reference = Reference::find_or_fail(id)
        .await
        .map_err(|_| "The reference was not found.".to_owned())?;
    let original_path = reference.original_path.clone();
    let thumbnail_path = reference.thumbnail_path.clone();
    reference
        .delete()
        .await
        .map_err(|_| "Could not delete the reference.".to_owned())?;
    reference_images::delete_files(&original_path, &thumbnail_path).await;
    Ok(json!({ "deleted": true, "id": id }))
}

pub(crate) async fn image(arguments: Value) -> Result<ToolResult, String> {
    let value = get(arguments).await?;
    Ok(ToolResult::json(json!({
        "id": value["id"],
        "original_image": value["original_image"],
        "image_metadata": value["image_metadata"]
    })))
}

pub(crate) async fn reindex(arguments: Value) -> Result<Value, String> {
    let id = id(&arguments)?;
    reference_embeddings::sync(id)
        .await
        .map_err(|_| "Semantic indexing failed. Configure a supported embedding provider and try again.".to_owned())?;
    Ok(json!({ "id": id, "indexed": true }))
}

async fn taxonomy_reference_ids(
    category_ids: &Option<Vec<i64>>,
    tag_ids: &Option<Vec<i64>>,
) -> Result<Option<Vec<i64>>, String> {
    let mut selected: Option<HashSet<i64>> = None;
    if let Some(category_ids) = category_ids.as_ref().filter(|ids| !ids.is_empty()) {
        if Category::find_many(category_ids.clone())
            .await
            .map_err(|_| "Could not validate category filters.".to_owned())?
            .len()
            != category_ids.len()
        {
            return Err("One or more category IDs do not exist.".into());
        }
        let ids: Vec<i64> = db::table("reference_category")
            .filter(col("category_id").is_in(category_ids))
            .pluck("reference_id")
            .await
            .map_err(|_| "Could not apply category filters.".to_owned())?;
        selected = Some(ids.into_iter().collect());
    }
    if let Some(tag_ids) = tag_ids.as_ref().filter(|ids| !ids.is_empty()) {
        if Tag::find_many(tag_ids.clone())
            .await
            .map_err(|_| "Could not validate tag filters.".to_owned())?
            .len()
            != tag_ids.len()
        {
            return Err("One or more tag IDs do not exist.".into());
        }
        let ids: Vec<i64> = db::table("reference_tag")
            .filter(col("tag_id").is_in(tag_ids))
            .pluck("reference_id")
            .await
            .map_err(|_| "Could not apply tag filters.".to_owned())?;
        let tag_matches: HashSet<_> = ids.into_iter().collect();
        selected = Some(match selected {
            Some(category_matches) => category_matches.intersection(&tag_matches).copied().collect(),
            None => tag_matches,
        });
    }
    Ok(selected.map(|ids| {
        let mut ids = ids.into_iter().collect::<Vec<_>>();
        ids.sort_unstable();
        ids
    }))
}

async fn validate_taxonomy(category_ids: &[i64], tag_ids: &[i64]) -> Result<(), String> {
    if Category::find_many(category_ids.to_vec())
        .await
        .map_err(|_| "Could not validate categories.".to_owned())?
        .len()
        != category_ids.len()
    {
        return Err("One or more category IDs do not exist.".into());
    }
    if Tag::find_many(tag_ids.to_vec())
        .await
        .map_err(|_| "Could not validate tags.".to_owned())?
        .len()
        != tag_ids.len()
    {
        return Err("One or more tag IDs do not exist.".into());
    }
    Ok(())
}

async fn reference_data(reference: &Reference, match_type: &str) -> Result<Value, String> {
    let mut categories = Vec::with_capacity(reference.categories.len());
    for category in &reference.categories {
        categories.push(json!({
            "id": category.id,
            "name": category.name,
            "path": category_path(category).await?,
            "parent_id": category.parent_id
        }));
    }
    let tags = reference
        .tags
        .iter()
        .map(|tag| json!({ "id": tag.id, "name": tag.name }))
        .collect::<Vec<_>>();
    let original_url = route!(crate::http::handlers::mcp::original_image, reference.id)
        .map_err(|_| "Could not build the original-image URL.".to_owned())?;

    Ok(json!({
        "id": reference.id,
        "title": reference.title,
        "description": reference.description,
        "notes": reference.notes,
        "source": reference.source,
        "attribution": reference.attribution,
        "categories": categories,
        "tags": tags,
        "image_metadata": {
            "content_type": reference.image_content_type,
            "size_bytes": reference.image_size_bytes,
            "width": reference.image_width,
            "height": reference.image_height
        },
        "original_image": {
            "uri": original_url,
            "kind": "original",
            "requires_bearer_auth": true
        },
        "match": match_type,
        "created_at": reference.created_at,
        "updated_at": reference.updated_at
    }))
}

async fn category_path(category: &Category) -> Result<String, String> {
    let mut names = vec![category.name.clone()];
    let mut parent_id = category.parent_id;
    let mut visited = HashSet::new();
    while let Some(id) = parent_id {
        if !visited.insert(id) {
            return Err("The category tree contains a cycle.".into());
        }
        let parent = Category::find(id)
            .await
            .map_err(|_| "Could not read category paths.".to_owned())?
            .ok_or_else(|| "A category parent was not found.".to_owned())?;
        names.push(parent.name.clone());
        parent_id = parent.parent_id;
    }
    names.reverse();
    Ok(names.join(" / "))
}

fn matches_metadata(reference: &Reference, source: Option<&str>, content_type: Option<&str>) -> bool {
    source.is_none_or(|source| {
        reference
            .source
            .as_deref()
            .is_some_and(|value| value.to_lowercase().contains(&source.to_lowercase()))
    }) && content_type.is_none_or(|content_type| reference.image_content_type == content_type)
}

fn required_string(arguments: &Value, key: &str, max_length: usize) -> Result<String, String> {
    let value = arguments
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("{key} is required."))?;
    if value.chars().count() > max_length {
        return Err(format!("{key} must be {max_length} characters or fewer."));
    }
    Ok(value.to_owned())
}

fn optional_string(arguments: &Value, key: &str, max_length: usize) -> Result<Option<String>, String> {
    match arguments.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => {
            let value = value
                .as_str()
                .ok_or_else(|| format!("{key} must be a string or null."))?
                .trim();
            if value.chars().count() > max_length {
                return Err(format!("{key} must be {max_length} characters or fewer."));
            }
            Ok((!value.is_empty()).then(|| value.to_owned()))
        }
    }
}

fn optional_field_string(arguments: &Value, key: &str, max_length: usize) -> Result<Option<Option<String>>, String> {
    if arguments.get(key).is_none() {
        return Ok(None);
    }
    optional_string(arguments, key, max_length).map(Some)
}

fn ids(arguments: &Value, key: &str) -> Result<Option<Vec<i64>>, String> {
    let Some(value) = arguments.get(key) else {
        return Ok(None);
    };
    let values = value
        .as_array()
        .ok_or_else(|| format!("{key} must be an array of positive integers."))?;
    let mut ids = Vec::with_capacity(values.len());
    for value in values {
        let id = value
            .as_i64()
            .filter(|id| *id > 0)
            .ok_or_else(|| format!("Every value in {key} must be a positive integer."))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    Ok(Some(ids))
}

fn id(arguments: &Value) -> Result<i64, String> {
    arguments
        .get("id")
        .and_then(Value::as_i64)
        .filter(|id| *id > 0)
        .ok_or_else(|| "id must be a positive integer.".to_owned())
}

fn decode_image(arguments: &Value, key: &str) -> Result<Option<Vec<u8>>, String> {
    let Some(value) = arguments.get(key) else {
        return Ok(None);
    };
    let encoded = value.as_str().ok_or_else(|| format!("{key} must be base64 text."))?;
    let encoded = encoded.rsplit_once(',').map_or(encoded, |(_, payload)| payload);
    if encoded.len() > MAX_IMAGE_BYTES * 2 {
        return Err("Image data must be 10 MB or smaller.".into());
    }
    let bytes = STANDARD
        .decode(encoded)
        .map_err(|_| "Image data is not valid base64.".to_owned())?;
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return Err("Image data must be 10 MB or smaller.".into());
    }
    Ok(Some(bytes))
}
