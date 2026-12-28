use std::io::Cursor;

use app::models::Reference;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::{DynamicImage, ImageFormat};
use laravel::ai;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const MCP_TOKEN: &str = "ai-base-k-test-access-token-with-more-than-32-bytes";

fn authenticated_app() -> Application {
    app::testing::configure()
        .with_env("MCP_ACCESS_TOKEN", MCP_TOKEN)
        .with_env("MCP_ALLOWED_ORIGINS", "http://localhost")
        .create()
}

#[laravel::test(app = authenticated_app)]
async fn mcp_requires_a_configured_bearer_token(app: Application) {
    app.post("/api/mcp")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover" }))
        .await
        .assert_unauthorized();
}

#[laravel::test(app = authenticated_app)]
async fn mcp_discovery_and_tool_list_follow_stateless_protocol_shape(app: Application) {
    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "server/discover")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover" }))
        .await
        .assert_ok()
        .assert_json_path("result.supportedVersions.0", "2026-07-28")
        .assert_json_path("result.capabilities.tools.listChanged", false);

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/list")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {
                "_meta": {
                    "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                    "io.modelcontextprotocol/clientCapabilities": {}
                }
            }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.tools.0.name", "references.search")
        .assert_json_path("result.tools.1.name", "references.get");
}

#[laravel::test(app = authenticated_app)]
async fn mcp_rejects_untrusted_origins_and_unknown_tools(app: Application) {
    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("origin", "https://untrusted.example")
        .header("mcp-method", "server/discover")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "server/discover" }))
        .await
        .assert_forbidden();

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "unknown.tool")
        .json(json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": "unknown.tool", "arguments": {} }
        }))
        .await
        .assert_ok()
        .assert_json_path("error.code", -32602);
}

#[laravel::test(app = authenticated_app)]
async fn mcp_creates_searches_reads_and_deletes_original_references(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let embeddings = ai::fake_embeddings().reply_with(|_| vec![ai::fake_embedding(768)]);
    let image_base64 = encoded_png();

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.create")
        .json(json!({
            "jsonrpc": "2.0", "id": 21, "method": "tools/call",
            "params": {
                "name": "references.create",
                "arguments": { "title": "Missing image" },
                "_meta": modern_meta()
            }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.isError", true);

    let category_response = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "categories.manage")
        .json(json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": { "name": "categories.manage", "arguments": { "action": "create", "name": "Design references" }, "_meta": modern_meta() }
        }))
        .await;
    category_response.assert_ok().assert_json_path("result.isError", false);

    let category = app::models::Category::first_where(app::models::Category::slug.eq("design-references"))
        .await?
        .expect("MCP category should exist");

    let tag_response = app
        .post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "tags.manage")
        .json(json!({
            "jsonrpc": "2.0", "id": 4, "method": "tools/call",
                "params": { "name": "tags.manage", "arguments": { "action": "create", "name": "Editorial" }, "_meta": modern_meta() }
        }))
        .await;
    tag_response.assert_ok().assert_json_path("result.isError", false);

    let tag = app::models::Tag::first_where(app::models::Tag::slug.eq("editorial"))
        .await?
        .expect("MCP tag should exist");

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.create")
        .json(json!({
            "jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": {
                "name": "references.create",
                "arguments": {
                    "title": "Quiet editorial landing page",
                    "description": "Large typography with a quiet grid.",
                    "source": "https://example.test/work",
                    "attribution": "Example Studio",
                    "category_ids": [category.id],
                    "tag_ids": [tag.id],
                    "image_base64": image_base64
                },
                "_meta": modern_meta()
            }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.isError", false)
        .assert_json_path(
            "result.structuredContent.reference.image_metadata.content_type",
            "image/png",
        );

    let reference = Reference::first_where(Reference::title.eq("Quiet editorial landing page"))
        .await?
        .expect("MCP reference should exist");
    assert!(reference.original_path.starts_with("references/"));
    assert!(reference.thumbnail_path.starts_with("thumbnails/"));
    disk.assert_exists(&reference.original_path).await;
    disk.assert_exists(&reference.thumbnail_path).await;

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.update")
        .json(json!({
            "jsonrpc": "2.0", "id": 51, "method": "tools/call",
            "params": {
                "name": "references.update",
                "arguments": {
                    "id": reference.id,
                    "title": "Quiet editorial landing page v2",
                    "description": "Updated editorial grid details."
                },
                "_meta": modern_meta()
            }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.isError", false);

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.get")
        .json(json!({
            "jsonrpc": "2.0", "id": 52, "method": "tools/call",
            "params": { "name": "references.get", "arguments": { "id": reference.id }, "_meta": modern_meta() }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.title", "Quiet editorial landing page v2")
        .assert_json_path("result.structuredContent.original_image.kind", "original")
        .assert_json_path("result.structuredContent.original_image.requires_bearer_auth", true);

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.search")
        .json(json!({
            "jsonrpc": "2.0", "id": 6, "method": "tools/call",
            "params": {
                "name": "references.search",
                "arguments": {
                    "query": "Quiet editorial",
                    "category_ids": [category.id],
                    "tag_ids": [tag.id],
                    "source": "example.test",
                    "content_type": "image/png",
                    "semantic": true
                },
                "_meta": modern_meta()
            }
        }))
        .await
        .assert_ok()
        .assert_json_path(
            "result.structuredContent.results.0.title",
            "Quiet editorial landing page v2",
        )
        .assert_json_path("result.structuredContent.results.0.match", "exact_and_semantic");
    assert!(matches!(
        app::models::ReferenceEmbedding::first_where(
            app::models::ReferenceEmbedding::reference_id.eq(reference.id)
        )
        .await?
        .expect("updated reference should have a semantic index")
        .content,
        content if content.contains("Updated editorial grid details.")
    ));

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.search")
        .json(json!({
            "jsonrpc": "2.0", "id": 61, "method": "tools/call",
            "params": {
                "name": "references.search",
                "arguments": { "query": "a phrase absent from reference text", "semantic": true },
                "_meta": modern_meta()
            }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.results.0.match", "semantic");
    embeddings.assert_generated(|request| {
        request.contains("search_document: Quiet editorial landing page") && request.dimensions == Some(768)
    });
    embeddings.assert_generated(|request| {
        request.contains("search_query: a phrase absent from reference text") && request.dimensions == Some(768)
    });
    embeddings.assert_generated_times(4);

    app.get(format!("/api/mcp/references/{}/image", reference.id))
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .await
        .assert_ok();

    app.post("/api/mcp")
        .header("authorization", format!("Bearer {MCP_TOKEN}"))
        .header("mcp-method", "tools/call")
        .header("mcp-name", "references.delete")
        .json(json!({
            "jsonrpc": "2.0", "id": 7, "method": "tools/call",
                "params": { "name": "references.delete", "arguments": { "id": reference.id }, "_meta": modern_meta() }
        }))
        .await
        .assert_ok()
        .assert_json_path("result.structuredContent.deleted", true);
    app.assert_database_missing("library_references", json!({ "id": reference.id }))
        .await;
    disk.assert_missing(&reference.original_path).await;
    disk.assert_missing(&reference.thumbnail_path).await;

    Ok(())
}

fn encoded_png() -> String {
    let mut bytes = Cursor::new(Vec::new());
    DynamicImage::new_rgb8(4, 4)
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("PNG fixture should encode");
    STANDARD.encode(bytes.into_inner())
}

fn modern_meta() -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
        "io.modelcontextprotocol/clientInfo": { "name": "ai-base-k-tests", "version": "0.1.0" }
    })
}
