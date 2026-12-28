use laravel::ai;
use laravel::db::Vector;
use laravel::model::create;

use crate::models::{Category, Reference, ReferenceEmbedding};

pub(crate) const EMBEDDING_DIMENSIONS: u32 = 768;

pub(crate) async fn sync(reference_id: i64) -> laravel::Result<()> {
    let reference = Reference::query()
        .with((Reference::categories, Reference::tags))
        .find_or_fail(reference_id)
        .await?;
    let content = embedding_content(&reference).await?;
    let existing = ReferenceEmbedding::first_where(ReferenceEmbedding::reference_id.eq(reference_id)).await?;

    if existing.as_ref().is_some_and(|embedding| embedding.content == content) {
        return Ok(());
    }

    if let Some(existing) = existing {
        existing.delete().await?;
    }

    let response = ai::embed(format!("search_document: {content}"))
        .dimensions(EMBEDDING_DIMENSIONS)
        .for_document()
        .await?;

    create!(ReferenceEmbedding {
        reference_id,
        content,
        embedding: Vector::from(response.embedding),
    })
    .await?;

    Ok(())
}

async fn embedding_content(reference: &Reference) -> laravel::Result<String> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let category_paths = reference
        .categories
        .iter()
        .filter_map(|category| category_path(category, &categories))
        .collect::<Vec<_>>();
    let tags = reference.tags.iter().map(|tag| tag.name.as_str()).collect::<Vec<_>>();

    let mut parts = vec![
        reference.title.clone(),
        reference.description.clone().unwrap_or_default(),
        reference.notes.clone().unwrap_or_default(),
        reference.source.clone().unwrap_or_default(),
        reference.attribution.clone().unwrap_or_default(),
        category_paths.join(" / "),
        tags.join(", "),
    ];
    parts.retain(|part| !part.is_empty());

    Ok(parts.join("\n"))
}

fn category_path(category: &Category, categories: &[Category]) -> Option<String> {
    let by_id: std::collections::HashMap<_, _> = categories.iter().map(|item| (item.id, item)).collect();
    let mut names = vec![category.name.as_str()];
    let mut parent_id = category.parent_id;

    while let Some(id) = parent_id {
        let parent = by_id.get(&id)?;
        names.push(parent.name.as_str());
        parent_id = parent.parent_id;
    }

    names.reverse();
    Some(names.join(" / "))
}
