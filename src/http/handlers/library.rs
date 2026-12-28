use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::Query;

use crate::http::handlers::references::{self, LibraryFilters};
use crate::models::{Category, Tag, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<LibraryFilters>,
) -> laravel::Result<Page> {
    let categories = Category::query().order_by(Category::name).get().await?;
    let tags = Tag::query().order_by(Tag::name).get().await?;
    let reference_cards = references::cards(&filters, &categories).await?;
    let filter_state = filters.state();
    let category_options = references::category_choices(&categories);
    let tag_options = references::tag_choices(&tags);

    Ok(inertia::render(
        "Library/Index",
        props! {
            "user" => &user.name,
            "references" => reference_cards,
            "filters" => filter_state,
            "categories" => category_options,
            "tags" => tag_options,
        },
    ))
}
