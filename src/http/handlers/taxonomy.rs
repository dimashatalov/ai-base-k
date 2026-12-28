use std::collections::HashSet;

use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::references::{category_choices, tag_choices};
use crate::models::{Category, Tag};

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

pub async fn index() -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;

    Ok(inertia::render(
        "Taxonomy/Index",
        props! {
            "categories" => category_choices(&categories),
            "tags" => tag_choices(&tags),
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
