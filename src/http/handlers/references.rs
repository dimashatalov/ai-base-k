use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Category, Reference, Tag};

#[derive(Clone, Serialize)]
pub(crate) struct CategoryChoice {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub parent_id: Option<i64>,
}

#[derive(Clone, Serialize)]
pub(crate) struct TagChoice {
    pub id: i64,
    pub name: String,
}

#[derive(Serialize)]
struct ReferenceData {
    id: i64,
    title: String,
    description: Option<String>,
    notes: Option<String>,
    source: Option<String>,
    attribution: Option<String>,
    original_url: String,
    thumbnail_url: String,
    image_content_type: String,
    image_size_bytes: i64,
    image_width: i64,
    image_height: i64,
    categories: Vec<CategoryChoice>,
    tags: Vec<TagChoice>,
}

#[derive(Serialize)]
pub(crate) struct ReferenceCard {
    id: i64,
    title: String,
    description: Option<String>,
    thumbnail_url: String,
    categories: Vec<CategoryChoice>,
    tags: Vec<TagChoice>,
}

#[laravel::query]
pub struct LibraryFilters {
    #[default]
    pub q: String,
    pub category_ids: Option<String>,
    pub tag_ids: Option<String>,
    pub sort: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct LibraryFilterState {
    q: String,
    category_ids: Vec<i64>,
    tag_ids: Vec<i64>,
    sort: String,
}

impl LibraryFilters {
    pub(crate) fn state(&self) -> LibraryFilterState {
        LibraryFilterState {
            q: self.q.trim().to_owned(),
            category_ids: parse_ids(self.category_ids.as_deref()),
            tag_ids: parse_ids(self.tag_ids.as_deref()),
            sort: self.sort_name().to_owned(),
        }
    }

    fn sort_name(&self) -> &'static str {
        if self.sort.as_deref() == Some("title") {
            "title"
        } else {
            "recent"
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewReference {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(max_length(20000))]
    notes: Option<String>,
    #[validate(max_length(2000))]
    source: Option<String>,
    #[validate(max_length(255))]
    attribution: Option<String>,
    #[serde(default)]
    category_ids: Vec<i64>,
    #[serde(default)]
    tag_ids: Vec<i64>,
    #[validate(required, image, max_kilobytes(10240))]
    image: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReference {
    #[validate(required, max_length(200))]
    title: String,
    #[validate(max_length(10000))]
    description: Option<String>,
    #[validate(max_length(20000))]
    notes: Option<String>,
    #[validate(max_length(2000))]
    source: Option<String>,
    #[validate(max_length(255))]
    attribution: Option<String>,
    #[serde(default)]
    category_ids: Vec<i64>,
    #[serde(default)]
    tag_ids: Vec<i64>,
    #[validate(image, max_kilobytes(10240))]
    image: Option<UploadedFile>,
}

pub async fn create(Authenticated(user): Authenticated<crate::models::User>) -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;
    let category_options = category_choices(&categories);
    let tag_options = tag_choices(&tags);

    Ok(inertia::render(
        "References/Form",
        props! {
            "mode" => "create",
            "user" => &user.name,
            "reference" => Option::<ReferenceData>::None,
            "categories" => category_options,
            "tags" => tag_options,
        },
    ))
}

pub async fn store(Valid(input): Valid<NewReference>) -> laravel::Result<Redirect> {
    validate_taxonomy(&input.category_ids, &input.tag_ids).await?;
    let image = crate::actions::reference_images::store_upload(&input.image).await?;

    let reference = match create!(Reference {
        title: input.title,
        description: input.description,
        notes: input.notes,
        source: input.source,
        attribution: input.attribution,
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
        Err(error) => {
            crate::actions::reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
            return Err(error);
        }
    };

    if let Err(error) = reference.categories().sync(&input.category_ids).await {
        reference.delete().await?;
        crate::actions::reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
        return Err(error);
    }
    if let Err(error) = reference.tags().sync(&input.tag_ids).await {
        reference.delete().await?;
        crate::actions::reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
        return Err(error);
    }
    let _ = crate::actions::reference_embeddings::sync(reference.id).await;

    Ok(Redirect::to(format!("/admin/references/{}", reference.id)))
}

pub async fn show(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<crate::models::User>,
) -> laravel::Result<Page> {
    let reference = load_reference(id).await?;
    let categories = Category::query().order_by(Category::name).get().await?;

    Ok(inertia::render(
        "References/Show",
        props! { "reference" => reference_data(reference, &categories), "user" => &user.name },
    ))
}

pub async fn edit(
    Params(id): Params<i64>,
    Authenticated(user): Authenticated<crate::models::User>,
) -> laravel::Result<Page> {
    let reference = load_reference(id).await?;
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;

    Ok(inertia::render(
        "References/Form",
        props! {
            "mode" => "edit",
            "user" => &user.name,
            "reference" => reference_data(reference, &categories),
            "categories" => category_choices(&categories),
            "tags" => tag_choices(&tags),
        },
    ))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<UpdateReference>) -> laravel::Result<Redirect> {
    validate_taxonomy(&input.category_ids, &input.tag_ids).await?;
    let mut reference = Reference::find_or_fail(id).await?;
    let replacement = match input.image.as_ref() {
        Some(image) => Some(crate::actions::reference_images::store_upload(image).await?),
        None => None,
    };
    let old_image_paths = (reference.original_path.clone(), reference.thumbnail_path.clone());

    if let Some(image) = replacement {
        if let Err(error) = update!(reference {
            title: input.title,
            description: input.description,
            notes: input.notes,
            source: input.source,
            attribution: input.attribution,
            original_path: image.original_path.clone(),
            thumbnail_path: image.thumbnail_path.clone(),
            image_content_type: image.content_type.clone(),
            image_size_bytes: image.size_bytes,
            image_width: image.width,
            image_height: image.height,
        })
        .await
        {
            crate::actions::reference_images::delete_files(&image.original_path, &image.thumbnail_path).await;
            return Err(error);
        }
        crate::actions::reference_images::delete_files(&old_image_paths.0, &old_image_paths.1).await;
    } else {
        update!(reference {
            title: input.title,
            description: input.description,
            notes: input.notes,
            source: input.source,
            attribution: input.attribution,
        })
        .await?;
    }

    reference.categories().sync(&input.category_ids).await?;
    reference.tags().sync(&input.tag_ids).await?;
    let _ = crate::actions::reference_embeddings::sync(reference.id).await;

    Ok(Redirect::to(format!("/admin/references/{id}")))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let reference = Reference::find_or_fail(id).await?;
    let original_path = reference.original_path.clone();
    let thumbnail_path = reference.thumbnail_path.clone();

    reference.delete().await?;
    crate::actions::reference_images::delete_files(&original_path, &thumbnail_path).await;

    Ok(Redirect::to("/admin"))
}

pub async fn image(Params((id, variant)): Params<(i64, String)>) -> laravel::Result<storage::FileResponse> {
    let reference = Reference::find_or_fail(id).await?;
    let path = match variant.as_str() {
        "original" => reference.original_path,
        "thumbnail" => reference.thumbnail_path,
        _ => return Err(laravel::abort(404)),
    };

    storage::disk("local")?.response(&path)
}

pub(crate) async fn cards(
    filters: &LibraryFilters,
    categories: &[Category],
) -> laravel::Result<laravel::pagination::Paginator<ReferenceCard>> {
    let category_paths: std::collections::HashMap<_, _> = category_choices(categories)
        .into_iter()
        .map(|category| (category.id, category))
        .collect();

    let query_text = filters.q.trim();
    let category_ids = parse_ids(filters.category_ids.as_deref());
    let tag_ids = parse_ids(filters.tag_ids.as_deref());
    let mut query = Reference::query().with((Reference::categories, Reference::tags));

    if !query_text.is_empty() {
        query = query.filter(
            Reference::title.contains(query_text)
                | Reference::description.contains(query_text)
                | Reference::notes.contains(query_text)
                | Reference::source.contains(query_text)
                | Reference::attribution.contains(query_text)
                | Reference::categories.exists_where(Category::name.contains(query_text))
                | Reference::tags.exists_where(Tag::name.contains(query_text)),
        );
    }
    if !category_ids.is_empty() {
        query = query.has_where(Reference::categories, Category::id.is_in(&category_ids));
    }
    if !tag_ids.is_empty() {
        query = query.has_where(Reference::tags, Tag::id.is_in(&tag_ids));
    }

    query = if filters.sort_name() == "title" {
        query.order_by(Reference::title).order_by(Reference::id)
    } else {
        query
            .order_by(Reference::created_at.desc())
            .order_by(Reference::id.desc())
    };

    Ok(query
        .paginate(24)
        .await?
        .with_query_string()
        .map(|reference| ReferenceCard {
            id: reference.id,
            title: reference.title.clone(),
            description: reference.description.clone(),
            thumbnail_url: format!("/admin/references/{}/image/thumbnail", reference.id),
            categories: reference
                .categories
                .iter()
                .filter_map(|category| category_paths.get(&category.id).cloned())
                .collect(),
            tags: reference.tags.iter().map(tag_choice).collect(),
        }))
}

fn parse_ids(value: Option<&str>) -> Vec<i64> {
    let mut ids = value
        .unwrap_or_default()
        .split(',')
        .filter_map(|value| value.trim().parse::<i64>().ok())
        .filter(|id| *id > 0)
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    ids.truncate(50);
    ids
}

pub(crate) fn category_choices(categories: &[Category]) -> Vec<CategoryChoice> {
    categories
        .iter()
        .map(|category| category_choice_with_path(category, categories))
        .collect()
}

pub(crate) fn tag_choices(tags: &[Tag]) -> Vec<TagChoice> {
    tags.iter().map(tag_choice).collect()
}

async fn load_reference(id: i64) -> laravel::Result<Reference> {
    Reference::query()
        .with((Reference::categories, Reference::tags))
        .find_or_fail(id)
        .await
}

fn reference_data(reference: Reference, all_categories: &[Category]) -> ReferenceData {
    ReferenceData {
        id: reference.id,
        title: reference.title.clone(),
        description: reference.description.clone(),
        notes: reference.notes.clone(),
        source: reference.source.clone(),
        attribution: reference.attribution.clone(),
        original_url: format!("/admin/references/{}/image/original", reference.id),
        thumbnail_url: format!("/admin/references/{}/image/thumbnail", reference.id),
        image_content_type: reference.image_content_type.clone(),
        image_size_bytes: reference.image_size_bytes,
        image_width: reference.image_width,
        image_height: reference.image_height,
        categories: reference
            .categories
            .iter()
            .map(|category| category_choice_with_path(category, all_categories))
            .collect(),
        tags: reference.tags.iter().map(tag_choice).collect(),
    }
}

fn category_choice_with_path(category: &Category, categories: &[Category]) -> CategoryChoice {
    let by_id: std::collections::HashMap<_, _> = categories.iter().map(|item| (item.id, item)).collect();
    let mut names = vec![category.name.as_str()];
    let mut parent_id = category.parent_id;

    while let Some(id) = parent_id {
        let Some(parent) = by_id.get(&id) else { break };
        names.push(parent.name.as_str());
        parent_id = parent.parent_id;
    }

    names.reverse();
    CategoryChoice {
        id: category.id,
        name: category.name.clone(),
        path: names.join(" / "),
        parent_id: category.parent_id,
    }
}

fn tag_choice(tag: &Tag) -> TagChoice {
    TagChoice {
        id: tag.id,
        name: tag.name.clone(),
    }
}

async fn validate_taxonomy(category_ids: &[i64], tag_ids: &[i64]) -> laravel::Result<()> {
    if Category::find_many(category_ids.to_vec()).await?.len() != category_ids.len() {
        invalid!(category_ids => "Choose categories that still exist.");
    }
    if Tag::find_many(tag_ids.to_vec()).await?.len() != tag_ids.len() {
        invalid!(tag_ids => "Choose tags that still exist.");
    }

    Ok(())
}
