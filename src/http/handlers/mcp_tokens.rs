use laravel::auth::{Authenticated, PersonalAccessToken};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::User;

const TASKBOARD_SCOPE: &str = "taskboard:mcp";

#[derive(Serialize)]
struct TokenSummary {
    id: i64,
    name: String,
    created_at: laravel::time::Timestamp,
    last_used_at: Option<laravel::time::Timestamp>,
    expires_at: Option<laravel::time::Timestamp>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewToken {
    #[validate(required, max_length(120))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = PersonalAccessToken::of(&user)
        .await?
        .into_iter()
        .filter(|token| token.can(TASKBOARD_SCOPE) && token.expires_at.is_none_or(|expires_at| !expires_at.is_past()))
        .map(|token| TokenSummary {
            id: token.id,
            name: token.name,
            created_at: token.created_at,
            last_used_at: token.last_used_at,
            expires_at: token.expires_at,
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "McpTokens/Index",
        props! {
            "user" => &user.name,
            "tokens" => tokens,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewToken>,
) -> laravel::Result<Redirect> {
    let name = input.name.trim();
    if name.is_empty() {
        invalid!(name => "Enter a name for this MCP token.");
    }

    let token = PersonalAccessToken::create(&user, name)
        .scopes([TASKBOARD_SCOPE])
        .await?;
    inertia::flash("plain_text_token", token.plain_text())?;

    Ok(Redirect::to("/admin/mcp-tokens"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let token = PersonalAccessToken::find(&user, id).await?.or_abort(404)?;
    if !token.can(TASKBOARD_SCOPE) {
        return Err(laravel::abort(404));
    }

    token.revoke().await?;

    Ok(Redirect::to("/admin/mcp-tokens"))
}
