use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::http::handlers::references;
use crate::models::{Category, Tag, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let category_count = Category::query().count().await?;
    let tag_count = Tag::query().count().await?;
    let reference_cards = references::cards().await?;

    Ok(inertia::render(
        "Library/Index",
        props! {
            "user" => &user.name,
            "references" => reference_cards,
            "category_count" => category_count,
            "tag_count" => tag_count,
        },
    ))
}
