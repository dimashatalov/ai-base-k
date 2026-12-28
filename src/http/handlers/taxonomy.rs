use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::references::{category_choices, tag_choices};
use crate::models::{Category, Tag, User};

#[derive(Serialize)]
struct ManagedCategory {
    id: i64,
    name: String,
    path: String,
    parent_id: Option<i64>,
    reference_count: u64,
}

#[derive(Serialize)]
struct ManagedTag {
    id: i64,
    name: String,
    reference_count: u64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CategoryInput {
    #[validate(required, max_length(120))]
    name: String,
    parent_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TagInput {
    #[validate(required, max_length(80))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let category_models = Category::query()
        .with_count(Category::references)
        .order_by(Category::name)
        .get()
        .await?;
    let tag_models = Tag::query()
        .with_count(Tag::references)
        .order_by(Tag::name)
        .get()
        .await?;
    let category_counts: std::collections::HashMap<_, _> = category_models
        .iter()
        .map(|category| (category.id, category.references.count()))
        .collect();
    let tag_counts: std::collections::HashMap<_, _> =
        tag_models.iter().map(|tag| (tag.id, tag.references.count())).collect();
    let categories = category_choices(&category_models)
        .into_iter()
        .map(|category| {
            let id = category.id;
            ManagedCategory {
                id,
                name: category.name,
                path: category.path,
                parent_id: category.parent_id,
                reference_count: category_counts.get(&id).copied().unwrap_or_default(),
            }
        })
        .collect::<Vec<_>>();
    let tags = tag_choices(&tag_models)
        .into_iter()
        .map(|tag| {
            let id = tag.id;
            ManagedTag {
                id,
                name: tag.name,
                reference_count: tag_counts.get(&id).copied().unwrap_or_default(),
            }
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Taxonomy/Index",
        props! {
            "user" => &user.name,
            "categories" => categories,
            "tags" => tags,
        },
    ))
}

pub async fn store_category(Valid(input): Valid<CategoryInput>) -> laravel::Result<Redirect> {
    validate_parent(input.parent_id, None).await?;
    let slug = slugify(&input.name);
    if slug.is_empty() {
        invalid!(name => "Enter a name with at least one letter or number.");
    }
    validate_category_slug(&slug, None).await?;

    create!(Category {
        name: input.name,
        slug,
        parent_id: input.parent_id,
    })
    .await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

pub async fn update_category(Params(id): Params<i64>, Valid(input): Valid<CategoryInput>) -> laravel::Result<Redirect> {
    validate_parent(input.parent_id, Some(id)).await?;
    let slug = slugify(&input.name);
    if slug.is_empty() {
        invalid!(name => "Enter a name with at least one letter or number.");
    }
    let mut category = Category::find_or_fail(id).await?;
    validate_category_slug(&slug, Some(id)).await?;

    update!(category {
        name: input.name,
        slug,
        parent_id: input.parent_id,
    })
    .await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

pub async fn destroy_category(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let category = Category::find_or_fail(id).await?;
    if Category::query().filter(Category::parent_id.eq(id)).count().await? > 0 {
        invalid!(category => "Move or delete child categories before deleting this category.");
    }

    category.delete().await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

pub async fn store_tag(Valid(input): Valid<TagInput>) -> laravel::Result<Redirect> {
    let slug = slugify(&input.name);
    if slug.is_empty() {
        invalid!(name => "Enter a name with at least one letter or number.");
    }
    validate_tag_slug(&slug, None).await?;

    create!(Tag { name: input.name, slug }).await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

pub async fn update_tag(Params(id): Params<i64>, Valid(input): Valid<TagInput>) -> laravel::Result<Redirect> {
    let slug = slugify(&input.name);
    if slug.is_empty() {
        invalid!(name => "Enter a name with at least one letter or number.");
    }
    let mut tag = Tag::find_or_fail(id).await?;
    validate_tag_slug(&slug, Some(id)).await?;

    update!(tag { name: input.name, slug }).await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

pub async fn destroy_tag(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Tag::find_or_fail(id).await?.delete().await?;

    Ok(Redirect::to("/admin/taxonomy"))
}

async fn validate_parent(parent_id: Option<i64>, category_id: Option<i64>) -> laravel::Result<()> {
    let Some(parent_id) = parent_id else { return Ok(()) };
    let Some(mut parent) = Category::find(parent_id).await? else {
        invalid!(parent_id => "Choose a parent category that still exists.");
    };
    let mut visited = HashSet::new();

    loop {
        if Some(parent.id) == category_id {
            invalid!(parent_id => "A category cannot be nested beneath itself.");
        }
        if !visited.insert(parent.id) {
            break;
        }
        let Some(next_id) = parent.parent_id else { break };
        let Some(next) = Category::find(next_id).await? else {
            break;
        };
        parent = next;
    }

    Ok(())
}

async fn validate_category_slug(slug: &str, category_id: Option<i64>) -> laravel::Result<()> {
    if let Some(category) = Category::first_where(Category::slug.eq(slug)).await?
        && Some(category.id) != category_id
    {
        invalid!(name => "A category with this name already exists.");
    }

    Ok(())
}

async fn validate_tag_slug(slug: &str, tag_id: Option<i64>) -> laravel::Result<()> {
    if let Some(tag) = Tag::first_where(Tag::slug.eq(slug)).await?
        && Some(tag.id) != tag_id
    {
        invalid!(name => "A tag with this name already exists.");
    }

    Ok(())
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
