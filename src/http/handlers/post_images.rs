use std::io::Cursor;

use image::{ImageFormat, ImageReader, Limits};
use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Sometimes};
use nid::Nanoid;
use serde::Serialize;
use tokio::sync::Semaphore;

use crate::http::handlers::{posts::ensure_changed, workspaces::owned_workspace};

static IMAGE_DECODERS: Semaphore = Semaphore::const_new(2);

#[laravel::input]
#[validate(anyone)]
pub struct StoreImage {
    #[validate(required, mimes("png", "jpg", "webp"), max_kilobytes(2048))]
    pub image: UploadedFile,
    #[serde(rename = "altText")]
    #[validate(max_length(500))]
    pub alt_text: Option<String>,
    #[validate(min_value(1))]
    pub revision: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateImage {
    #[serde(rename = "altText")]
    #[validate(max_length(500))]
    pub alt_text: Sometimes<Option<String>>,
    #[validate(min_value(1))]
    pub revision: i64,
}

#[laravel::input]
#[validate(anyone)]
pub struct DeleteImage {
    #[validate(min_value(1))]
    pub revision: i64,
}

#[derive(db::FromRow)]
struct Draft {
    revision: i64,
}

#[derive(db::FromRow)]
struct ImageMetadata {
    id: String,
    alt_text: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ImageProps {
    id: String,
    alt_text: String,
    url: String,
}

#[derive(db::FromRow)]
struct ImageBytes {
    mime_type: String,
    bytes: Vec<u8>,
}

#[derive(db::FromRow)]
struct ImagePositions {
    count: i64,
    next_position: i64,
}

pub async fn index(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let (draft, images) = db::transaction(async |tx| {
        let draft = db::query!(tx, "SELECT revision FROM posts WHERE id = {post_id} AND workspace_id = {workspace_id} AND status = 'draft' FOR SHARE")
            .select_one_as::<Draft>().await?.ok_or_else(|| laravel::abort(404))?;
        let images = db::query!(tx, "SELECT id, alt_text FROM post_images WHERE post_id = {post_id} ORDER BY position")
            .select_as::<ImageMetadata>().await?;
        Ok((draft, images))
    }).await?;
    let base = images_url(workspace_id, &post_id);
    let images = images
        .into_iter()
        .map(|image| ImageProps {
            url: format!("{base}/{}", image.id),
            id: image.id,
            alt_text: image.alt_text,
        })
        .collect::<Vec<_>>();
    Ok(inertia::render(
        "posts/images",
        props! {
            "workspaceId" => workspace.id,
            "postId" => post_id,
            "revision" => draft.revision,
            images
        },
    )
    .without_ssr()
    .encrypt_history(true)
    .with_header("cache-control", "no-store"))
}

pub async fn show(
    session: Session,
    Params((workspace_id, post_id, image_id)): Params<(String, String, String)>,
) -> laravel::Result<impl IntoResponse> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let image = db::query!("SELECT post_images.mime_type, post_images.bytes FROM post_images JOIN posts ON posts.id = post_images.post_id WHERE post_images.id = {image_id} AND posts.id = {post_id} AND posts.workspace_id = {workspace_id} AND posts.status = 'draft'")
        .select_one_as::<ImageBytes>().await?.ok_or_else(|| laravel::abort(404))?;
    Ok(image
        .bytes
        .with_header("content-type", image.mime_type)
        .with_header("x-content-type-options", "nosniff")
        .with_header("cache-control", "no-store"))
}

pub async fn store(
    session: Session,
    Params((workspace_id, post_id)): Params<(String, String)>,
    Valid(input): Valid<StoreImage>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let alt_text = valid_alt_text(input.alt_text)?;
    let (mime_type, bytes) = validate_image(input.image.bytes().await?).await?;
    let revision = input.revision;
    let id: Nanoid = Nanoid::new();
    let id = id.to_string();
    let changed = db::transaction(async |tx| {
        let changed = db::query!(tx, "UPDATE posts SET revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
            .update().await?;
        if changed == 0 { return Ok(changed); }
        let positions = db::query!(tx, "SELECT COUNT(*) AS count, COALESCE(MAX(position) + 1, 0) AS next_position FROM post_images WHERE post_id = {post_id}")
            .select_one_as::<ImagePositions>().await?.ok_or_else(|| laravel::abort(500))?;
        if positions.count >= 4 {
            return Err(InvalidInput::new().with("image", "Add up to four images.").into());
        }
        let position = positions.next_position;
        db::query!(tx, "INSERT INTO post_images (id, post_id, position, alt_text, mime_type, bytes) VALUES ({id}, {post_id}, {position}, {alt_text}, {mime_type}, {bytes})")
            .insert().await?;
        Ok(changed)
    }).await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(Redirect::to(images_url(workspace_id, &post_id)))
}

pub async fn update(
    session: Session,
    Params((workspace_id, post_id, image_id)): Params<(String, String, String)>,
    Valid(input): Valid<UpdateImage>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let alt_text = match input.alt_text {
        Sometimes::Missing => {
            return Err(InvalidInput::new()
                .with("altText", "Enter alt text, or submit an empty value.")
                .into());
        }
        Sometimes::Present(value) => valid_alt_text(value)?,
    };
    let revision = input.revision;
    let changed = db::transaction(async |tx| {
        let changed = db::query!(tx, "UPDATE posts SET revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
            .update().await?;
        if changed == 0 { return Ok(changed); }
        let image_changed = db::query!(tx, "UPDATE post_images SET alt_text = {alt_text} WHERE id = {image_id} AND post_id = {post_id}").update().await?;
        if image_changed == 0 { return Err(laravel::abort(404)); }
        Ok(changed)
    }).await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(Redirect::to(images_url(workspace_id, &post_id)))
}

pub async fn destroy(
    session: Session,
    Params((workspace_id, post_id, image_id)): Params<(String, String, String)>,
    Valid(input): Valid<DeleteImage>,
) -> laravel::Result<Redirect> {
    let workspace = owned_workspace(&session, workspace_id).await?;
    let workspace_id = &workspace.id;
    let revision = input.revision;
    let changed = db::transaction(async |tx| {
        let changed = db::query!(tx, "UPDATE posts SET revision = revision + 1, updated_at = CURRENT_TIMESTAMP WHERE id = {post_id} AND workspace_id = {workspace_id} AND revision = {revision} AND status = 'draft'")
            .update().await?;
        if changed == 0 { return Ok(changed); }
        let deleted = db::query!(tx, "DELETE FROM post_images WHERE id = {image_id} AND post_id = {post_id}").delete().await?;
        if deleted == 0 { return Err(laravel::abort(404)); }
        Ok(changed)
    }).await?;
    ensure_changed(changed, workspace_id, &post_id).await?;
    Ok(Redirect::to(images_url(workspace_id, &post_id)))
}

async fn validate_image(bytes: Vec<u8>) -> laravel::Result<(&'static str, Vec<u8>)> {
    let format = image::guess_format(&bytes)
        .ok()
        .filter(|format| matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP))
        .ok_or_else(invalid_image)?;
    let permit = IMAGE_DECODERS.try_acquire().map_err(|_| laravel::abort(503))?;
    let (valid, bytes) = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let mut limits = Limits::default();
        limits.max_image_width = Some(4096);
        limits.max_image_height = Some(4096);
        limits.max_alloc = Some(96 * 1024 * 1024);
        let mut reader = ImageReader::with_format(Cursor::new(&bytes), format);
        reader.limits(limits);
        (reader.decode().is_ok(), bytes)
    })
    .await
    .map_err(|_| laravel::abort(500))?;
    if !valid {
        return Err(invalid_image());
    }
    Ok((format.to_mime_type(), bytes))
}

fn invalid_image() -> laravel::Error {
    InvalidInput::new()
        .with(
            "image",
            "Choose a valid PNG, JPEG, or WebP image up to 4096 pixels wide and high.",
        )
        .into()
}

fn valid_alt_text(alt_text: Option<String>) -> laravel::Result<String> {
    let alt_text = alt_text.unwrap_or_default();
    if alt_text.contains('\0') {
        return Err(InvalidInput::new().with("altText", "Remove null characters.").into());
    }
    Ok(alt_text)
}

fn images_url(workspace_id: &str, post_id: &str) -> String {
    format!("/workspaces/{workspace_id}/posts/{post_id}/images")
}
