use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth, library};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/admin"));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/admin", library::show);
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
