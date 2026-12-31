use std::io::Cursor;

use image::{DynamicImage, ImageFormat, ImageReader, Limits};
use laravel::http::UploadedFile;
use laravel::storage;
use laravel::validation::invalid;

const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;
const MAX_IMAGE_DIMENSION: u32 = 8192;
const MAX_IMAGE_PIXELS: u64 = 12_000_000;
const MAX_IMAGE_DECODE_BYTES: u64 = 64 * 1024 * 1024;
const IMAGE_SIZE_MESSAGE: &str = "Images must be at most 8192 pixels per side and 12 megapixels.";
const DAMAGED_IMAGE_MESSAGE: &str = "This image file is damaged. Choose a valid PNG, JPEG, WebP, or GIF.";

pub(crate) struct StoredAttachment {
    pub(crate) storage_path: String,
    pub(crate) thumbnail_path: Option<String>,
    pub(crate) original_name: String,
    pub(crate) content_type: String,
    pub(crate) size_bytes: i64,
}

pub(crate) enum StoreAttachmentError {
    Validation(String),
    Backend(laravel::Error),
}

impl From<laravel::Error> for StoreAttachmentError {
    fn from(error: laravel::Error) -> Self {
        Self::Backend(error)
    }
}

pub(crate) async fn store_upload(
    upload: &UploadedFile,
    project_id: i64,
    owner_path: &str,
) -> laravel::Result<StoredAttachment> {
    let bytes = upload.bytes().await?;
    match store_bytes(&bytes, upload.client_name(), project_id, owner_path).await {
        Ok(stored) => Ok(stored),
        Err(StoreAttachmentError::Validation(message)) => invalid!(file => message),
        Err(StoreAttachmentError::Backend(error)) => Err(error),
    }
}

pub(crate) async fn store_bytes(
    bytes: &[u8],
    client_name: &str,
    project_id: i64,
    owner_path: &str,
) -> Result<StoredAttachment, StoreAttachmentError> {
    if bytes.is_empty() {
        return Err(StoreAttachmentError::Validation("Choose a non-empty file.".into()));
    }
    if bytes.len() > MAX_FILE_BYTES {
        return Err(StoreAttachmentError::Validation(
            "Choose a file no larger than 10 MiB.".into(),
        ));
    }

    let (extension, content_type, image) =
        inspect(bytes, client_name).map_err(|message| StoreAttachmentError::Validation(message.into()))?;
    let original_name = safe_name(client_name);
    let storage_path = format!(
        "project-attachments/{project_id}/{owner_path}/{}.{}",
        uuid::Uuid::new_v4(),
        extension
    );
    storage::disk("local")?.put(&storage_path, bytes.to_vec()).await?;

    let thumbnail_path = if let Some(image) = image {
        let thumbnail = thumbnail(image)?;
        let path = format!(
            "project-attachments/{project_id}/{owner_path}/thumbnails/{}.png",
            uuid::Uuid::new_v4()
        );
        if let Err(error) = storage::disk("local")?.put(&path, thumbnail).await {
            let _ = storage::disk("local")?.delete(&storage_path).await;
            return Err(StoreAttachmentError::Backend(error));
        }
        Some(path)
    } else {
        None
    };

    Ok(StoredAttachment {
        storage_path,
        thumbnail_path,
        original_name,
        content_type,
        size_bytes: bytes.len() as i64,
    })
}

pub(crate) async fn delete_files(storage_path: &str, thumbnail_path: Option<&str>) {
    if let Ok(disk) = storage::disk("local") {
        let _ = disk.delete(storage_path).await;
        if let Some(thumbnail_path) = thumbnail_path {
            let _ = disk.delete(thumbnail_path).await;
        }
    }
}

fn inspect(bytes: &[u8], client_name: &str) -> Result<(&'static str, String, Option<DynamicImage>), &'static str> {
    if let Ok(format) = image::guess_format(bytes) {
        let (extension, content_type) = match format {
            ImageFormat::Gif => ("gif", "image/gif"),
            ImageFormat::Jpeg => ("jpg", "image/jpeg"),
            ImageFormat::Png => ("png", "image/png"),
            ImageFormat::WebP => ("webp", "image/webp"),
            _ => {
                return Err("Choose a PNG, JPEG, WebP, or GIF image, PDF, TXT, or MD file.");
            }
        };
        let image = decode_image(bytes, format)?;
        return Ok((extension, content_type.to_owned(), Some(image)));
    }

    if bytes.starts_with(b"%PDF-") {
        return Ok(("pdf", "application/pdf".to_owned(), None));
    }

    let extension = client_name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default();
    if (extension == "txt" || extension == "md") && std::str::from_utf8(bytes).is_ok() {
        let content_type = if extension == "md" {
            "text/markdown"
        } else {
            "text/plain"
        };
        return Ok((
            if extension == "md" { "md" } else { "txt" },
            content_type.to_owned(),
            None,
        ));
    }

    Err("Choose a PNG, JPEG, WebP, or GIF image, PDF, TXT, or MD file.")
}

fn decode_image(bytes: &[u8], format: ImageFormat) -> Result<DynamicImage, &'static str> {
    let dimensions = ImageReader::with_format(Cursor::new(bytes), format)
        .into_dimensions()
        .map_err(|_| DAMAGED_IMAGE_MESSAGE)?;
    validate_image_dimensions(dimensions.0, dimensions.1)?;

    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_IMAGE_DIMENSION);
    limits.max_image_height = Some(MAX_IMAGE_DIMENSION);
    limits.max_alloc = Some(MAX_IMAGE_DECODE_BYTES);
    reader.limits(limits);
    reader.decode().map_err(|error| match error {
        image::ImageError::Limits(_) => IMAGE_SIZE_MESSAGE,
        _ => DAMAGED_IMAGE_MESSAGE,
    })
}

fn validate_image_dimensions(width: u32, height: u32) -> Result<(), &'static str> {
    if width == 0
        || height == 0
        || width > MAX_IMAGE_DIMENSION
        || height > MAX_IMAGE_DIMENSION
        || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS
    {
        return Err(IMAGE_SIZE_MESSAGE);
    }
    Ok(())
}

fn safe_name(value: &str) -> String {
    let name = value.rsplit(['/', '\\']).next().unwrap_or_default();
    let sanitized = name
        .chars()
        .filter(|character| !character.is_control())
        .collect::<String>();
    let sanitized = sanitized.trim();
    if sanitized.is_empty() {
        "attachment".to_owned()
    } else {
        sanitized.chars().take(255).collect()
    }
}

fn thumbnail(image: DynamicImage) -> laravel::Result<Vec<u8>> {
    let mut output = Cursor::new(Vec::new());
    image
        .thumbnail(640, 480)
        .write_to(&mut output, ImageFormat::Png)
        .map_err(|_| laravel::abort(422))?;
    Ok(output.into_inner())
}

#[cfg(test)]
mod tests {
    use super::validate_image_dimensions;

    #[test]
    fn image_dimensions_respect_side_and_total_pixel_limits() {
        assert!(validate_image_dimensions(4000, 3000).is_ok());
        assert!(validate_image_dimensions(8193, 1).is_err());
        assert!(validate_image_dimensions(4000, 3001).is_err());
    }
}
