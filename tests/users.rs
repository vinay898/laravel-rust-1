use app::models::{Role, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_cannot_manage_users(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get("/users").acting_as(&member).await.assert_forbidden();
    app.post("/users")
        .acting_as(&member)
        .form([
            ("name", "X"),
            ("email", "x@example.com"),
            ("role", "admin"),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_forbidden();
    app.delete(&format!("/users/{}", other.id)).acting_as(&member).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_list_and_create_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/users").acting_as(&admin).await.assert_ok().assert_inertia().component("Users/Index");

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "New Person"),
            ("email", "new@example.com"),
            ("role", "member"),
            ("password", "secret-password-1"),
            ("password_confirmation", "secret-password-1"),
        ])
        .await
        .assert_redirect_to("/users");

    app.assert_database_has("users", json!({ "email": "new@example.com", "role": "member" })).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_update_users_and_their_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.put(&format!("/users/{}", member.id))
        .acting_as(&admin)
        .form([
            ("name", "Promoted"),
            ("email", member.email.as_str()),
            ("role", "admin"),
            ("password", "brand-new-password"),
            ("password_confirmation", "brand-new-password"),
        ])
        .await
        .assert_redirect_to("/users");

    let member = User::find_or_fail(member.id).await?;
    assert_eq!(member.name, "Promoted");
    assert_eq!(member.role, Role::Admin);

    app.post("/logout").acting_as(&admin).await;
    app.post("/login")
        .form([("email", member.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_authenticated_as(&member);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_demote_or_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put(&format!("/users/{}", admin.id))
        .acting_as(&admin)
        .form([("name", "Me"), ("email", admin.email.as_str()), ("role", "member")])
        .await
        .assert_invalid(&["role"]);

    app.delete(&format!("/users/{}", admin.id)).acting_as(&admin).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_other_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.delete(&format!("/users/{}", member.id)).acting_as(&admin).await.assert_redirect_to("/users");

    app.assert_model_missing(&member).await;

    Ok(())
}
