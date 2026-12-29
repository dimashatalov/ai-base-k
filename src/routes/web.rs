use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, installation, library, references, taxonomy, users};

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
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
