use std::io::Cursor;

use image::{DynamicImage, ImageFormat};
use laravel::http::UploadedFile;
use laravel::storage;
use laravel::validation::invalid;

const MAX_FILE_BYTES: usize = 10 * 1024 * 1024;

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
        let image = match image::load_from_memory_with_format(bytes, format) {
            Ok(image) => image,
            Err(_) => {
                return Err("This image file is damaged. Choose a valid PNG, JPEG, WebP, or GIF.");
            }
        };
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
