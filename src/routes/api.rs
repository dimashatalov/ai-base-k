use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::mcp;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.post("/mcp", mcp::handle);
    route.get("/mcp", mcp::method_not_allowed);
    route.get("/mcp/references/{reference}/image", mcp::original_image);
}
