use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::issues;
use crate::models::{Role, User};

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    // The first account becomes the admin, so a fresh install can manage users right away...
    let role = if User::query().exists().await? {
        Role::Member
    } else {
        Role::Admin
    };

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role,
    })
    .await?;

    auth.login(&user).await?;

    inertia::flash("toast", format!("Welcome, {}!", user.name))?;

    Ok(redirect!(issues::index))
}
