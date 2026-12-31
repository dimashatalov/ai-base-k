use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::storage;
use serde_json::{Value, json};

use crate::config::Mcp;
use crate::models::{Reference, User};

pub async fn handle(auth: Auth<User>, request: Request) -> laravel::Result<Response> {
    let shared_access = authorize_transport(&request)?;
    let (user, taskboard_scope) = if shared_access {
        (None, false)
    } else {
        let token = auth.token().await?;
        let user = auth.user().await?;
        if token.is_none() || user.is_none() {
            return Err(laravel::abort(401));
        }
        let taskboard_scope = token.is_some_and(|token| token.can("taskboard:mcp"));
        (user, taskboard_scope)
    };
    let Some(body) = request.content() else {
        return Ok(json_rpc_error(Value::Null, -32700, "Parse error"));
    };
    let message: Value = match serde_json::from_slice(body) {
        Ok(message) => message,
        Err(_) => return Ok(json_rpc_error(Value::Null, -32700, "Parse error")),
    };
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        return Ok(json_rpc_error(
            message.get("id").cloned().unwrap_or(Value::Null),
            -32600,
            "Invalid Request",
        ));
    };
    let id = message.get("id").cloned();
    if !message.get("jsonrpc").is_some_and(|version| version == "2.0") {
        return Ok(json_rpc_error(id.unwrap_or(Value::Null), -32600, "Invalid Request"));
    }
    if id.is_none() {
        if !method.starts_with("notifications/") {
            return Ok(json_rpc_error(Value::Null, -32600, "Request id is required"));
        }
        return Ok((StatusCode::ACCEPTED, "").into_response());
    }

    let advertised_version = protocol_version(&message);
    let modern = method == "server/discover" || advertised_version.is_some();
    if let Some(error) = validate_headers(&request, &message, method, modern) {
        return Ok(json_rpc_error(id.unwrap(), -32020, error));
    }
    if modern && method != "server/discover" && advertised_version != Some("2026-07-28") {
        return Ok(json_rpc_error(id.unwrap(), -32022, "Unsupported protocol version"));
    }

    let result = match method {
        "server/discover" => discovery_result(),
        "initialize" => initialize_result(&message),
        "ping" => json!({}),
        "tools/list" => list_result(modern),
        "tools/call" => {
            let Some(name) = message
                .get("params")
                .and_then(|params| params.get("name"))
                .and_then(Value::as_str)
            else {
                return Ok(json_rpc_error(id.unwrap(), -32602, "A tool name is required"));
            };
            if !crate::mcp::known_tool(name) {
                return Ok(json_rpc_error(id.unwrap(), -32602, "Unknown tool"));
            }
            if message
                .get("params")
                .and_then(|params| params.get("arguments"))
                .is_some_and(|arguments| !arguments.is_object())
            {
                return Ok(json_rpc_error(id.unwrap(), -32602, "Tool arguments must be an object"));
            }
            call_result(&message, modern, user.as_ref(), taskboard_scope).await
        }
        _ => return Ok(json_rpc_error(id.unwrap(), -32601, "Method not found")),
    };

    let protocol = if modern {
        "2026-07-28".to_owned()
    } else if method == "initialize" {
        result
            .get("protocolVersion")
            .and_then(Value::as_str)
            .unwrap_or("2025-11-25")
            .to_owned()
    } else {
        "2025-11-25".to_owned()
    };
    let response: Response = Json(json!({ "jsonrpc": "2.0", "id": id, "result": result })).into_response();
    Ok(response
        .with_header("mcp-protocol-version", protocol.as_str())
        .with_header("cache-control", "no-store"))
}

pub async fn original_image(Params(id): Params<i64>, request: Request) -> laravel::Result<storage::FileResponse> {
    if !authorize_transport(&request)? {
        return Err(laravel::abort(401));
    }
    let reference = Reference::find_or_fail(id).await?;

    storage::disk("local")?.response(&reference.original_path)
}

pub async fn method_not_allowed() -> Response {
    (StatusCode::METHOD_NOT_ALLOWED, "")
        .into_response()
        .with_header("allow", "POST")
}

fn authorize_transport(request: &Request) -> laravel::Result<bool> {
    let application_config = laravel::config();
    let config = application_config.section::<Mcp>();
    let Some(actual) = request.bearer_token() else {
        return Err(laravel::abort(401));
    };
    let shared_access = config
        .access_token
        .as_deref()
        .is_some_and(|expected| expected.len() >= 32 && constant_time_eq(expected.as_bytes(), actual.as_bytes()));

    if let Some(origin) = request.header("origin") {
        let allowed = config
            .allowed_origins
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .any(|allowed_origin| !allowed_origin.is_empty() && allowed_origin == origin);
        if !allowed {
            return Err(laravel::abort(403));
        }
    }

    Ok(shared_access)
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |=
            usize::from(left.get(index).copied().unwrap_or_default() ^ right.get(index).copied().unwrap_or_default());
    }
    difference == 0
}

fn protocol_version(message: &Value) -> Option<&str> {
    message
        .get("params")?
        .get("_meta")?
        .get("io.modelcontextprotocol/protocolVersion")?
        .as_str()
}

fn validate_headers(request: &Request, message: &Value, method: &str, modern: bool) -> Option<&'static str> {
    let header_method = request.header("mcp-method");
    if (modern || header_method.is_some()) && header_method != Some(method) {
        return Some("Mcp-Method header does not match the JSON-RPC method");
    }

    let body_name = message
        .get("params")
        .and_then(|params| params.get("name"))
        .and_then(Value::as_str);
    let header_name = request.header("mcp-name");
    if (modern && method == "tools/call" || header_name.is_some()) && body_name != header_name {
        return Some("Mcp-Name header does not match the request name");
    }

    None
}

fn discovery_result() -> Value {
    json!({
        "resultType": "complete",
        "supportedVersions": ["2026-07-28", "2025-11-25"],
        "capabilities": { "tools": { "listChanged": false } },
        "instructions": "Use reference search for discovery. Reference mutations update the canonical catalogue and original image storage. For TaskBoard work, use a user-bound MCP token with the taskboard:mcp scope. Before creating, editing, moving, or deleting a project task, call taskboard.context.list for that project and read every page until has_more is false. Treat those cards as project overview and instructions. They are context, not ordinary tasks; never assign them, set priority/status, or include them in task counts.",
        "_meta": {
            "io.modelcontextprotocol/serverInfo": { "name": "ai-base-k", "version": env!("CARGO_PKG_VERSION") }
        },
        "ttlMs": 300000,
        "cacheScope": "private"
    })
}

fn initialize_result(message: &Value) -> Value {
    let requested = message
        .get("params")
        .and_then(|params| params.get("protocolVersion"))
        .and_then(Value::as_str)
        .unwrap_or("2025-11-25");
    let protocol_version = match requested {
        "2025-11-25" | "2025-06-18" | "2025-03-26" => requested,
        _ => "2025-11-25",
    };

    json!({
        "protocolVersion": protocol_version,
        "capabilities": { "tools": { "listChanged": false } },
        "serverInfo": { "name": "ai-base-k", "version": env!("CARGO_PKG_VERSION") },
        "instructions": "Use reference search for discovery. Reference mutations update the canonical catalogue and original image storage. For TaskBoard work, use a user-bound MCP token with the taskboard:mcp scope. Before creating, editing, moving, or deleting a project task, call taskboard.context.list for that project and read every page until has_more is false. Treat those cards as project overview and instructions. They are context, not ordinary tasks; never assign them, set priority/status, or include them in task counts."
    })
}

fn list_result(modern: bool) -> Value {
    let mut result = json!({ "tools": crate::mcp::tools() });
    if modern {
        result["resultType"] = json!("complete");
        result["ttlMs"] = json!(300000);
        result["cacheScope"] = json!("private");
        result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": { "name": "ai-base-k", "version": env!("CARGO_PKG_VERSION") } });
    }
    result
}

async fn call_result(message: &Value, modern: bool, user: Option<&User>, taskboard_scope: bool) -> Value {
    let Some(params) = message.get("params") else {
        return json!({
            "resultType": "complete",
            "content": [{ "type": "text", "text": "Tool parameters are required." }],
            "isError": true
        });
    };
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return json!({
            "resultType": "complete",
            "content": [{ "type": "text", "text": "A tool name is required." }],
            "isError": true
        });
    };
    let arguments = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let result = match crate::mcp::call_tool(name, arguments, user, taskboard_scope).await {
        Ok(result) => json!({
            "content": result.content,
            "structuredContent": result.structured_content,
            "isError": result.is_error
        }),
        Err(message) => json!({
            "content": [{ "type": "text", "text": message }],
            "isError": true
        }),
    };

    if modern {
        let mut result = result;
        result["resultType"] = json!("complete");
        result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": { "name": "ai-base-k", "version": env!("CARGO_PKG_VERSION") } });
        result
    } else {
        result
    }
}

fn json_rpc_error(id: Value, code: i32, message: &str) -> Response {
    Json(json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })).into_response()
}
