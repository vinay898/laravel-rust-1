use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Issue, Role, User, UserPolicy};

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::manage))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    role: Role,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::manage))]
pub struct EditUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    role: Role,
    #[fill(skip)]
    #[validate(password, confirmed)]
    password: Option<Password>,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;

    let users = User::query()
        .with_count(User::reported_issues)
        .with_count(User::assigned_issues)
        .order_by(User::name)
        .paginate(20)
        .await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn create(user: Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;

    Ok(inertia::render("Users/Create", props! {}))
}

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    create!(User {
        email_verified_at: laravel::now(),
        ..input
    })
    .await?;

    inertia::flash("toast", "User created.")?;

    Ok(redirect!(index))
}

pub async fn edit(user: Authenticated<User>, target: User) -> laravel::Result<Page> {
    user.authorize(UserPolicy::manage, ()).await?;

    Ok(inertia::render("Users/Edit", props! { user => target }))
}

pub async fn update(
    Authenticated(current): Authenticated<User>,
    mut target: User,
    Valid(input): Valid<EditUser>,
) -> laravel::Result<Redirect> {
    if current.id == target.id && input.role != Role::Admin {
        laravel::validation::invalid!(role => "You can't remove your own admin role.");
    }

    update!(target { ..&input }).await?;

    if let Some(password) = &input.password {
        update!(target { password: password }).await?;
    }

    inertia::flash("toast", "User updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, target: User) -> laravel::Result<Redirect> {
    user.authorize(UserPolicy::delete, &target).await?;

    Issue::query().filter(Issue::reporter_id.eq(target.id)).delete().await?;
    target.delete().await?;

    inertia::flash("toast", "User deleted.")?;

    Ok(redirect!(index))
}
