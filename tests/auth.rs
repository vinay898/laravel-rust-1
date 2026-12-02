use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/issues").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_first_registered_user_becomes_admin(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Ada"),
            ("email", "Ada@Example.com"),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_redirect_to("/issues")
        .assert_authenticated();

    let ada = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();
    assert_eq!(ada.role, Role::Admin);

    app.post("/register")
        .form([
            ("name", "Bob"),
            ("email", "bob@example.com"),
            ("password", "secret-password-2"),
            ("password_confirmation", "secret-password-2"),
        ])
        .await
        .assert_redirect();

    let bob = User::first_where(User::email.eq("bob@example.com")).await?.unwrap();
    assert_eq!(bob.role, Role::Member);

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_unique_email(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;
    let existing = create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/register")
        .form([
            ("name", "Copy"),
            ("email", existing.email.as_str()),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/issues").assert_authenticated_as(&user);

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/login").assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}
