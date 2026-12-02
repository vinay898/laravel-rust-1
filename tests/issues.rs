use app::models::{Issue, Status, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_issue_list_shows_issues(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Issue::factory().count(3).create().await?;

    app.get("/issues")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Issues/Index")
        .has_count("issues.data", 3);

    Ok(())
}

#[laravel::test]
async fn issues_can_be_filtered_by_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Issue::factory() { status: Status::Closed }).await?;
    create!(Issue::factory() { status: Status::Open }).await?;

    app.get("/issues?status=closed")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("issues.data", 1)
        .equals("issues.data.0.status", "closed");

    Ok(())
}

#[laravel::test]
async fn users_can_create_issues(app: Application) -> laravel::Result<()> {
    let reporter = User::factory().create().await?;
    let assignee = User::factory().create().await?;
    let assignee_id = assignee.id.to_string();

    app.post("/issues")
        .acting_as(&reporter)
        .form([
            ("title", "Broken link"),
            ("description", "The footer link 404s."),
            ("status", "open"),
            ("assignee_id", assignee_id.as_str()),
        ])
        .await
        .assert_redirect();

    app.assert_database_has(
        "issues",
        json!({ "title": "Broken link", "reporter_id": reporter.id, "assignee_id": assignee.id, "status": "open" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_an_issue_validates_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/issues")
        .acting_as(&user)
        .form([("title", ""), ("description", "x"), ("status", "bogus"), ("assignee_id", "999999")])
        .await
        .assert_invalid(&["title", "status", "assignee_id"]);

    Ok(())
}

#[laravel::test]
async fn reporters_can_update_their_issues(app: Application) -> laravel::Result<()> {
    let reporter = User::factory().create().await?;
    let issue = create!(Issue::factory() { reporter: &reporter }).await?;

    app.put(&format!("/issues/{}", issue.id))
        .acting_as(&reporter)
        .form([("title", "Updated"), ("description", "Now fixed"), ("status", "closed"), ("assignee_id", "")])
        .await
        .assert_redirect();

    let issue = Issue::find_or_fail(issue.id).await?;
    assert_eq!(issue.title, "Updated");
    assert_eq!(issue.status, Status::Closed);

    Ok(())
}

#[laravel::test]
async fn other_members_cannot_edit_or_delete_an_issue(app: Application) -> laravel::Result<()> {
    let stranger = User::factory().create().await?;
    let issue = Issue::factory().create().await?;

    app.get(&format!("/issues/{}/edit", issue.id)).acting_as(&stranger).await.assert_forbidden();

    app.put(&format!("/issues/{}", issue.id))
        .acting_as(&stranger)
        .form([("title", "Hijacked"), ("description", "x"), ("status", "open")])
        .await
        .assert_forbidden();

    app.delete(&format!("/issues/{}", issue.id)).acting_as(&stranger).await.assert_forbidden();

    app.assert_model_exists(&issue).await;

    Ok(())
}

#[laravel::test]
async fn assignees_can_update_but_not_delete(app: Application) -> laravel::Result<()> {
    let assignee = User::factory().create().await?;
    let issue = create!(Issue::factory() { assignee_id: assignee.id }).await?;

    app.get(&format!("/issues/{}/edit", issue.id)).acting_as(&assignee).await.assert_ok();
    app.delete(&format!("/issues/{}", issue.id)).acting_as(&assignee).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_any_issue(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let issue = Issue::factory().create().await?;

    app.delete(&format!("/issues/{}", issue.id)).acting_as(&admin).await.assert_redirect();

    app.assert_model_missing(&issue).await;

    Ok(())
}
