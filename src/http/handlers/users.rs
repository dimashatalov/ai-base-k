use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::actions::users as user_actions;
use crate::models::{AdminPolicy, User, UserRole};

#[derive(Serialize)]
struct UserRecord {
    id: u64,
    name: String,
    email: String,
    role: String,
    created_at: laravel::time::Timestamp,
    is_primary_admin: bool,
    can_demote: bool,
}

#[derive(Serialize)]
struct UserFilters {
    q: String,
}

#[laravel::query]
pub struct UserQuery {
    #[default]
    q: String,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage_users))]
pub struct NewUser {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required)]
    role: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required)]
    password_confirmation: String,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage_users))]
pub struct UpdateUser {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(required)]
    role: String,
}

#[laravel::input]
#[validate(authorize(AdminPolicy::manage_users))]
pub struct SetPassword {
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required)]
    password_confirmation: String,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<UserQuery>,
) -> laravel::Result<Page> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;

    let search = filters.q.trim();
    let mut query = User::query();
    if !search.is_empty() {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }
    let models = query.order_by(User::name).order_by(User::id).get().await?;
    let administrators = User::query()
        .filter(User::role.eq(UserRole::Administrator.as_str()))
        .get()
        .await?;
    let administrator_count = administrators.len();
    let users = models
        .into_iter()
        .map(|user| user_record(user, administrator_count))
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Users/Index",
        props! {
            "user" => &actor.name,
            "users" => users,
            "filters" => UserFilters { q: search.to_owned() },
        },
    ))
}

pub async fn create(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;

    Ok(inertia::render(
        "Users/Form",
        props! {
            "user" => &actor.name,
            "mode" => "create",
            "record" => Option::<UserRecord>::None,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;
    let role = parse_role(&input.role)?;
    user_actions::create_user(input.name, input.email, role, input.password).await?;

    Ok(Redirect::to("/admin/users"))
}

pub async fn edit(
    Params(id): Params<u64>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Page> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;
    let user = User::find_or_fail(id).await?;
    let administrator_count = User::query()
        .filter(User::role.eq(UserRole::Administrator.as_str()))
        .get()
        .await?
        .len();

    Ok(inertia::render(
        "Users/Form",
        props! {
            "user" => &actor.name,
            "mode" => "edit",
            "record" => user_record(user, administrator_count),
        },
    ))
}

pub async fn update(
    Params(id): Params<u64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;
    let role = parse_role(&input.role)?;
    user_actions::update_user(id, input.name, input.email, role).await?;

    Ok(Redirect::to(format!("/admin/users/{id}/edit")))
}

pub async fn update_password(
    Params(id): Params<u64>,
    Authenticated(actor): Authenticated<User>,
    Valid(input): Valid<SetPassword>,
) -> laravel::Result<Redirect> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;
    user_actions::update_password(id, input.password).await?;

    Ok(Redirect::to(format!("/admin/users/{id}/edit")))
}

pub async fn destroy(
    Params(id): Params<u64>,
    Authenticated(actor): Authenticated<User>,
) -> laravel::Result<Redirect> {
    actor.authorize(AdminPolicy::manage_users, ()).await?;
    user_actions::delete_user(id).await?;

    Ok(Redirect::to("/admin/users"))
}

fn parse_role(value: &str) -> laravel::Result<UserRole> {
    let Some(role) = UserRole::parse(value) else {
        invalid!(role => "Choose Administrator or User.");
    };

    Ok(role)
}

fn user_record(user: User, administrator_count: usize) -> UserRecord {
    let can_demote = !user.is_primary_admin && (!user.is_administrator() || administrator_count > 1);

    UserRecord {
        id: user.id,
        name: user.name,
        email: user.email,
        role: user.role,
        created_at: user.created_at,
        is_primary_admin: user.is_primary_admin,
        can_demote,
    }
}
