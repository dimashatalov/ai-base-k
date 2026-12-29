use std::io::Cursor;

use image::{DynamicImage, GenericImageView, ImageFormat};
use laravel::http::UploadedFile;
use laravel::storage;
use laravel::validation::invalid;

const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const THUMBNAIL_WIDTH: u32 = 640;
const THUMBNAIL_HEIGHT: u32 = 480;

pub(crate) struct StoredImage {
    pub(crate) original_path: String,
    pub(crate) thumbnail_path: String,
    pub(crate) content_type: String,
    pub(crate) size_bytes: i64,
    pub(crate) width: i64,
    pub(crate) height: i64,
}

pub(crate) async fn store_upload(upload: &UploadedFile) -> laravel::Result<StoredImage> {
    let bytes = upload.bytes().await?;
    store_bytes(bytes).await
}

pub(crate) async fn store_bytes(bytes: Vec<u8>) -> laravel::Result<StoredImage> {
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return Err(laravel::abort(422));
    }

    let Ok(format) = image::guess_format(&bytes) else {
        invalid!(image => "This file could not be read as an image. Choose a valid image file.");
    };
    let extension = match format {
        ImageFormat::Bmp => "bmp",
        ImageFormat::Gif => "gif",
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Png => "png",
        ImageFormat::Tiff => "tiff",
        ImageFormat::WebP => "webp",
        _ => invalid!(image => "This file could not be read as an image. Choose a valid image file."),
    };
    let content_type = match format {
        ImageFormat::Bmp => "image/bmp",
        ImageFormat::Gif => "image/gif",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Png => "image/png",
        ImageFormat::Tiff => "image/tiff",
        ImageFormat::WebP => "image/webp",
        _ => invalid!(image => "This file could not be read as an image. Choose a valid image file."),
    };
    let Ok(decoded) = image::load_from_memory_with_format(&bytes, format) else {
        invalid!(image => "This file could not be read as an image. Choose a valid image file.");
    };
    let (width, height) = decoded.dimensions();
    let thumbnail = make_thumbnail(decoded)?;
    let id = uuid::Uuid::new_v4();
    let original_path = format!("references/{id}.{extension}");
    let thumbnail_path = format!("thumbnails/{id}.png");
    let disk = storage::disk("local")?;

    disk.put(&original_path, bytes.clone()).await?;
    if let Err(error) = disk.put(&thumbnail_path, thumbnail).await {
        let _ = disk.delete(&original_path).await;
        return Err(error);
    }

    Ok(StoredImage {
        original_path,
        thumbnail_path,
        content_type: content_type.to_owned(),
        size_bytes: bytes.len() as i64,
        width: width as i64,
        height: height as i64,
    })
}

pub(crate) async fn delete_files(original_path: &str, thumbnail_path: &str) {
    if let Ok(disk) = storage::disk("local") {
        let _ = disk.delete_many([original_path, thumbnail_path]).await;
    }
}

fn make_thumbnail(image: DynamicImage) -> laravel::Result<Vec<u8>> {
    let resized = image.thumbnail(THUMBNAIL_WIDTH, THUMBNAIL_HEIGHT);
    let mut output = Cursor::new(Vec::new());
    resized
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|_| laravel::abort(422))?;
    Ok(output.into_inner())
}
