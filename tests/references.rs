use std::io::Cursor;

use app::models::{Category, Reference, Tag, User};
use image::{DynamicImage, ImageFormat, Rgb};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guests_cannot_open_catalogue_or_taxonomy_pages(app: Application) {
    app.get("/admin/references/create").await.assert_redirect_to("/login");
    app.get("/admin/taxonomy").await.assert_redirect_to("/login");
    app.post("/admin/references").await.assert_redirect_to("/login");
    app.post("/admin/categories").await.assert_redirect_to("/login");
    app.post("/admin/tags").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn administrators_can_create_a_reference_with_one_thumbnail_and_multiple_links(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = admin_user().await?;
    let category = create!(Category {
        name: "Design",
        slug: "design",
        parent_id: None
    })
    .await?;
    let child = create!(Category {
        name: "Landing pages",
        slug: "landing-pages",
        parent_id: Some(category.id)
    })
    .await?;
    let tag = create!(Tag {
        name: "Editorial",
        slug: "editorial"
    })
    .await?;
    let child_id = child.id.to_string();
    let tag_id = tag.id.to_string();

    let response = app
        .post("/admin/references")
        .acting_as(&user)
        .attach("image", Attachment::fake_image("reference.png", 80, 60))
        .form([
            ("title", "Quiet editorial landing page"),
            ("description", "Large typography and a calm grid."),
            ("notes", "Keep the title scale and whitespace in mind."),
            ("source", "https://example.test/work"),
            ("attribution", "Example Studio"),
            ("category_ids[]", child_id.as_str()),
            ("tag_ids[]", tag_id.as_str()),
        ])
        .await;

    response.assert_redirect();

    let reference = Reference::first_where(Reference::title.eq("Quiet editorial landing page"))
        .await?
        .expect("reference should have been stored");
    assert_eq!(
        reference.description.as_deref(),
        Some("Large typography and a calm grid.")
    );
    assert_eq!(reference.image_width, 80);
    assert_eq!(reference.image_height, 60);
    assert_eq!(reference.image_content_type, "image/png");
    assert!(reference.original_path.starts_with("references/"));
    assert!(reference.thumbnail_path.starts_with("thumbnails/"));
    assert_ne!(reference.original_path, reference.thumbnail_path);
    app.assert_database_has(
        "reference_category",
        json!({
            "reference_id": reference.id,
            "category_id": child.id,
        }),
    )
    .await;
    app.assert_database_has(
        "reference_tag",
        json!({
            "reference_id": reference.id,
            "tag_id": tag.id,
        }),
    )
    .await;
    disk.assert_exists(&reference.original_path).await;
    disk.assert_exists(&reference.thumbnail_path).await;

    app.get(format!("/admin/references/{}/image/original", reference.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn administrators_can_update_and_delete_references_and_their_media(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = admin_user().await?;
    let first_category = create!(Category {
        name: "Design",
        slug: "design",
        parent_id: None
    })
    .await?;
    let second_category = create!(Category {
        name: "Code",
        slug: "code",
        parent_id: None
    })
    .await?;
    let first_tag = create!(Tag {
        name: "Minimal",
        slug: "minimal"
    })
    .await?;
    let second_tag = create!(Tag {
        name: "Motion",
        slug: "motion"
    })
    .await?;
    let first_category_id = first_category.id.to_string();
    let first_tag_id = first_tag.id.to_string();

    app.post("/admin/references")
        .acting_as(&user)
        .attach("image", Attachment::fake_image("first.png", 32, 24))
        .form([
            ("title", "First title"),
            ("category_ids[]", first_category_id.as_str()),
            ("tag_ids[]", first_tag_id.as_str()),
        ])
        .await
        .assert_redirect();

    let mut reference = Reference::first_where(Reference::title.eq("First title"))
        .await?
        .expect("reference should have been stored");
    let original_path = reference.original_path.clone();
    let thumbnail_path = reference.thumbnail_path.clone();
    let second_category_id = second_category.id.to_string();
    let second_tag_id = second_tag.id.to_string();

    app.put(format!("/admin/references/{}", reference.id))
        .acting_as(&user)
        .form([
            ("title", "Updated title"),
            ("description", "Updated notes from the source."),
            ("category_ids[]", second_category_id.as_str()),
            ("tag_ids[]", second_tag_id.as_str()),
        ])
        .await
        .assert_redirect_to(format!("/admin/references/{}", reference.id));

    reference.refresh().await?;
    assert_eq!(reference.title, "Updated title");
    assert_eq!(reference.description.as_deref(), Some("Updated notes from the source."));
    app.assert_database_missing(
        "reference_category",
        json!({
            "reference_id": reference.id,
            "category_id": first_category.id,
        }),
    )
    .await;
    app.assert_database_has(
        "reference_category",
        json!({
            "reference_id": reference.id,
            "category_id": second_category.id,
        }),
    )
    .await;
    app.assert_database_missing(
        "reference_tag",
        json!({
            "reference_id": reference.id,
            "tag_id": first_tag.id,
        }),
    )
    .await;
    app.assert_database_has(
        "reference_tag",
        json!({
            "reference_id": reference.id,
            "tag_id": second_tag.id,
        }),
    )
    .await;

    app.delete(format!("/admin/references/{}", reference.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin");
    app.assert_database_missing("library_references", json!({ "id": reference.id }))
        .await;
    disk.assert_missing(&original_path).await;
    disk.assert_missing(&thumbnail_path).await;

    Ok(())
}

#[laravel::test]
async fn taxonomy_admin_can_create_nested_categories_and_tags(app: Application) -> laravel::Result<()> {
    let user = admin_user().await?;
    app.post("/admin/categories")
        .acting_as(&user)
        .form([("name", "Design"), ("parent_id", "")])
        .await
        .assert_redirect_to("/admin/taxonomy");

    let mut parent = Category::first_where(Category::slug.eq("design"))
        .await?
        .expect("parent category should exist");
    let parent_id = parent.id.to_string();
    app.post("/admin/categories")
        .acting_as(&user)
        .form([("name", "Guides"), ("parent_id", parent_id.as_str())])
        .await
        .assert_redirect_to("/admin/taxonomy");

    let child = Category::first_where(Category::slug.eq("guides"))
        .await?
        .expect("child category should exist");
    assert_eq!(child.parent_id, Some(parent.id));
    let child_id = child.id.to_string();

    app.put(format!("/admin/categories/{}", parent.id))
        .acting_as(&user)
        .form([("name", "Design"), ("parent_id", child_id.as_str())])
        .await
        .assert_invalid(&["parent_id"]);
    parent.refresh().await?;
    assert_eq!(parent.parent_id, None);

    app.post("/admin/tags")
        .acting_as(&user)
        .form([("name", "Reusable patterns")])
        .await
        .assert_redirect_to("/admin/taxonomy");
    let tag = Tag::first_where(Tag::slug.eq("reusable-patterns"))
        .await?
        .expect("tag should exist");
    assert_eq!(tag.name, "Reusable patterns");

    Ok(())
}

#[laravel::test]
async fn library_search_matches_reference_text_taxonomy_and_selected_filters(app: Application) -> laravel::Result<()> {
    let user = admin_user().await?;
    let category = create!(Category {
        name: "Editorial",
        slug: "editorial",
        parent_id: None
    })
    .await?;
    let tag = create!(Tag {
        name: "Zine layout",
        slug: "zine-layout"
    })
    .await?;
    let reference = create!(Reference {
        title: "Quiet composition",
        description: Some("A restrained page with a large title."),
        notes: Some("Keep this layout in mind."),
        source: Some("https://example.test/editorial"),
        attribution: Some("Example studio"),
        original_path: "references/search-original.png",
        thumbnail_path: "thumbnails/search-thumbnail.png",
        image_content_type: "image/png",
        image_size_bytes: 128,
        image_width: 40,
        image_height: 30,
    })
    .await?;
    reference.categories().sync(&[category.id]).await?;
    reference.tags().sync(&[tag.id]).await?;

    app.get(format!(
        "/admin?q=zine&category_ids={}&tag_ids={}&sort=title",
        category.id, tag.id
    ))
    .acting_as(&user)
    .await
    .assert_inertia()
    .component("Library/Index")
    .equals("filters.q", "zine")
    .equals("filters.category_ids.0", category.id)
    .equals("filters.tag_ids.0", tag.id)
    .equals("filters.sort", "title")
    .equals("references.total", 1)
    .equals("references.data.0.title", "Quiet composition");

    Ok(())
}

#[laravel::test]
async fn unsupported_reference_uploads_are_rejected(app: Application) -> laravel::Result<()> {
    let user = admin_user().await?;

    app.post("/admin/references")
        .acting_as(&user)
        .attach("image", Attachment::fake("document.pdf", 8))
        .form([("title", "Not an image")])
        .await
        .assert_invalid(&["image"]);

    Ok(())
}

#[laravel::test]
async fn oversized_reference_images_are_rejected(app: Application) -> laravel::Result<()> {
    let user = admin_user().await?;
    let image = image::RgbImage::from_fn(2200, 2200, |x, y| {
        let value = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
        let value = (value ^ (value >> 13)).wrapping_mul(1_274_126_177);
        let value = value ^ (value >> 16);
        Rgb([value as u8, (value >> 8) as u8, (value >> 16) as u8])
    });
    let mut encoded = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image)
        .write_to(&mut encoded, ImageFormat::Png)
        .expect("the test image should encode as PNG");
    let image_bytes = encoded.into_inner();
    assert!(image_bytes.len() > 10 * 1024 * 1024);

    app.post("/admin/references")
        .acting_as(&user)
        .attach("image", Attachment::from_data(image_bytes, "oversized.png"))
        .form([("title", "Oversized image")])
        .await
        .assert_invalid(&["image"]);

    Ok(())
}

#[laravel::test]
async fn malformed_reference_images_return_field_errors_and_preserve_create_input(
    app: Application,
) -> laravel::Result<()> {
    let user = admin_user().await?;

    app.post("/admin/references")
        .from("/admin/references/create")
        .acting_as(&user)
        .attach("image", Attachment::from_data(malformed_png(), "malformed.png"))
        .form([("title", "Keep this title"), ("description", "Keep this description")])
        .await
        .assert_redirect_back_with_errors(&["image"])
        .assert_invalid_messages(&[(
            "image",
            "This file could not be read as an image. Choose a valid image file.",
        )])
        .assert_session_has_input("title", "Keep this title")
        .assert_session_has_input("description", "Keep this description");

    assert!(
        Reference::first_where(Reference::title.eq("Keep this title"))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn malformed_replacement_preserves_the_existing_image_and_valid_replacement_still_works(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = admin_user().await?;
    app.post("/admin/references")
        .acting_as(&user)
        .attach("image", Attachment::fake_image("original.png", 32, 24))
        .form([("title", "Original title"), ("description", "Original description")])
        .await
        .assert_redirect();

    let mut reference = Reference::first_where(Reference::title.eq("Original title"))
        .await?
        .expect("reference should have been stored");
    let original_path = reference.original_path.clone();
    let thumbnail_path = reference.thumbnail_path.clone();
    let edit_path = format!("/admin/references/{}/edit", reference.id);

    app.put(format!("/admin/references/{}", reference.id))
        .from(&edit_path)
        .acting_as(&user)
        .attach("image", Attachment::from_data(malformed_png(), "malformed.png"))
        .form([
            ("title", "Keep the original title"),
            ("description", "Keep the original description"),
        ])
        .await
        .assert_redirect_back_with_errors(&["image"])
        .assert_invalid_messages(&[(
            "image",
            "This file could not be read as an image. Choose a valid image file.",
        )])
        .assert_session_has_input("title", "Keep the original title")
        .assert_session_has_input("description", "Keep the original description");

    reference.refresh().await?;
    assert_eq!(reference.title, "Original title");
    assert_eq!(reference.description.as_deref(), Some("Original description"));
    assert_eq!(reference.original_path, original_path);
    assert_eq!(reference.thumbnail_path, thumbnail_path);
    disk.assert_exists(&original_path).await;
    disk.assert_exists(&thumbnail_path).await;

    app.get(&edit_path)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("References/Form")
        .equals(
            "reference.original_url",
            format!("/admin/references/{}/image/original", reference.id),
        )
        .equals(
            "reference.thumbnail_url",
            format!("/admin/references/{}/image/thumbnail", reference.id),
        );

    app.put(format!("/admin/references/{}", reference.id))
        .acting_as(&user)
        .attach("image", Attachment::fake_image("replacement.png", 48, 36))
        .form([("title", "Updated title"), ("description", "Updated description")])
        .await
        .assert_redirect_to(format!("/admin/references/{}", reference.id));

    reference.refresh().await?;
    assert_eq!(reference.title, "Updated title");
    assert_eq!(reference.description.as_deref(), Some("Updated description"));
    assert_eq!(reference.image_width, 48);
    assert_eq!(reference.image_height, 36);
    assert_ne!(reference.original_path, original_path);
    assert_ne!(reference.thumbnail_path, thumbnail_path);
    disk.assert_missing(&original_path).await;
    disk.assert_missing(&thumbnail_path).await;
    disk.assert_exists(&reference.original_path).await;
    disk.assert_exists(&reference.thumbnail_path).await;

    Ok(())
}

fn malformed_png() -> Vec<u8> {
    b"\x89PNG\r\n\x1a\nnot an image".to_vec()
}

async fn admin_user() -> laravel::Result<User> {
    create!(User::factory() {
        role: "administrator",
        password: "test-password-with-at-least-sixteen-characters",
    })
    .await
}
