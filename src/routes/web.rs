use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, installation, library, mcp_tokens, projects, references, taxonomy, users};

pub fn routes(route: &mut Router) {
    route.get("/", installation::root);
    route.get("/install", installation::show);
    route
        .post("/install", installation::store)
        .middleware(Throttle::per_minute(5).bucket("initial-install"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/admin", library::show);
        route.get("/admin/references/create", references::create);
        route.post("/admin/references", references::store);
        route.get("/admin/references/{reference}", references::show);
        route.get("/admin/references/{reference}/edit", references::edit);
        route.put("/admin/references/{reference}", references::update);
        route.delete("/admin/references/{reference}", references::destroy);
        route.get("/admin/references/{reference}/image/{variant}", references::image);
        route.get("/admin/taxonomy", taxonomy::index);
        route.post("/admin/categories", taxonomy::store_category);
        route.put("/admin/categories/{category}", taxonomy::update_category);
        route.delete("/admin/categories/{category}", taxonomy::destroy_category);
        route.post("/admin/tags", taxonomy::store_tag);
        route.put("/admin/tags/{tag}", taxonomy::update_tag);
        route.delete("/admin/tags/{tag}", taxonomy::destroy_tag);
        route.get("/admin/users", users::index);
        route.get("/admin/users/create", users::create);
        route.post("/admin/users", users::store);
        route.get("/admin/users/{user}/edit", users::edit);
        route.put("/admin/users/{user}", users::update);
        route.put("/admin/users/{user}/password", users::update_password);
        route.delete("/admin/users/{user}", users::destroy);
        route.get("/admin/mcp-tokens", mcp_tokens::index);
        route.post("/admin/mcp-tokens", mcp_tokens::store);
        route.delete("/admin/mcp-tokens/{token}", mcp_tokens::destroy);
        route.get("/admin/projects", projects::index);
        route.get("/admin/projects/create", projects::create);
        route.post("/admin/projects", projects::store);
        route.get("/admin/projects/{project}", projects::show);
        route.get("/admin/projects/{project}/settings", projects::settings);
        route.post("/admin/projects/{project}/invitations", projects::invite);
        route.post(
            "/admin/projects/{project}/invitations/{invitation}/resend",
            projects::resend_invitation,
        );
        route.delete(
            "/admin/projects/{project}/invitations/{invitation}",
            projects::revoke_invitation,
        );
        route.post(
            "/admin/projects/{project}/members/{member}/role",
            projects::change_member_role,
        );
        route.delete("/admin/projects/{project}/members/{member}", projects::remove_member);
        route.post("/admin/projects/{project}/context", projects::store_context);
        route.put("/admin/projects/{project}/context/{card}", projects::update_context);
        route.delete("/admin/projects/{project}/context/{card}", projects::archive_context);
        route.post(
            "/admin/projects/{project}/context/{card}/attachments",
            projects::store_context_attachment,
        );
        route.get(
            "/admin/projects/{project}/context/{card}/attachments/{attachment}",
            projects::context_attachment,
        );
        route.get(
            "/admin/projects/{project}/context/{card}/attachments/{attachment}/preview",
            projects::context_attachment_preview,
        );
        route.delete(
            "/admin/projects/{project}/context/{card}/attachments/{attachment}",
            projects::destroy_context_attachment,
        );
        route.post("/admin/projects/{project}/columns", projects::store_column);
        route.put("/admin/projects/{project}/columns/{column}", projects::update_column);
        route.post(
            "/admin/projects/{project}/columns/{column}/position",
            projects::move_column,
        );
        route.delete("/admin/projects/{project}/columns/{column}", projects::archive_column);
        route.post("/admin/projects/{project}/tasks", projects::store_task);
        route.get("/admin/projects/{project}/tasks/{task}", projects::show_task);
        route.put("/admin/projects/{project}/tasks/{task}", projects::update_task);
        route.post("/admin/projects/{project}/tasks/{task}/move", projects::move_task);
        route.delete("/admin/projects/{project}/tasks/{task}", projects::destroy_task);
        route.post(
            "/admin/projects/{project}/tasks/{task}/comments",
            projects::store_comment,
        );
        route.put(
            "/admin/projects/{project}/tasks/{task}/comments/{comment}",
            projects::update_comment,
        );
        route.delete(
            "/admin/projects/{project}/tasks/{task}/comments/{comment}",
            projects::destroy_comment,
        );
        route.post(
            "/admin/projects/{project}/tasks/{task}/attachments",
            projects::store_attachment,
        );
        route.get(
            "/admin/projects/{project}/tasks/{task}/attachments/{attachment}",
            projects::attachment,
        );
        route.get(
            "/admin/projects/{project}/tasks/{task}/attachments/{attachment}/preview",
            projects::attachment_preview,
        );
        route.delete(
            "/admin/projects/{project}/tasks/{task}/attachments/{attachment}",
            projects::destroy_attachment,
        );
        route.get("/project-invitations/{token}", projects::show_invitation);
        route.post("/project-invitations/{token}", projects::accept_invitation);
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
