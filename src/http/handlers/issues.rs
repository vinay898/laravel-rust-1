use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::models::{Issue, IssuePolicy, Status, User};

#[laravel::query]
#[derive(Serialize)]
pub struct IssueFilters {
    status: Option<Status>,
    assignee: Option<i64>,
    #[default]
    #[validate(max_length(100))]
    q: String,
}

#[laravel::input(fills = Issue)]
#[validate(authenticated)]
pub struct NewIssue {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(10000))]
    description: String,
    status: Status,
    #[validate(exists(User::id))]
    assignee_id: Option<i64>,
}

#[laravel::input(fills = Issue)]
#[validate(authorize(IssuePolicy::update, route("issue")))]
pub struct EditIssue {
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(10000))]
    description: String,
    status: Status,
    #[validate(exists(User::id))]
    assignee_id: Option<i64>,
}

#[derive(Serialize)]
struct Assignee {
    id: i64,
    name: String,
}

#[laravel::auth::page(home)]
pub async fn index(Query(filters): Query<IssueFilters>) -> laravel::Result<Page> {
    let issues = Issue::query()
        .with((Issue::reporter, Issue::assignee))
        .filter(filters.status.map(|status| Issue::status.eq(status)))
        .filter(filters.assignee.map(|id| Issue::assignee_id.eq(id)))
        .filter((!filters.q.is_empty()).then(|| Issue::title.contains(&filters.q)))
        .order_by(Issue::id.desc())
        .paginate(15)
        .await?;

    Ok(inertia::render(
        "Issues/Index",
        props! { issues, filters, assignees => assignees().await? },
    ))
}

pub async fn create() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Issues/Create",
        props! { assignees => assignees().await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewIssue>,
) -> laravel::Result<Redirect> {
    let issue = create!(Issue {
        reporter: &user,
        ..input
    })
    .await?;

    inertia::flash("toast", "Issue created.")?;

    Ok(redirect!(show, &issue))
}

pub async fn show(user: Authenticated<User>, mut issue: Issue) -> laravel::Result<Page> {
    issue.load((Issue::reporter, Issue::assignee)).await?;

    let can = json!({
        "update": user.can(IssuePolicy::update, &issue).await?,
        "delete": user.can(IssuePolicy::delete, &issue).await?,
    });

    Ok(inertia::render("Issues/Show", props! { issue, can }))
}

pub async fn edit(user: Authenticated<User>, issue: Issue) -> laravel::Result<Page> {
    user.authorize(IssuePolicy::update, &issue).await?;

    Ok(inertia::render(
        "Issues/Edit",
        props! { issue, assignees => assignees().await? },
    ))
}

pub async fn update(mut issue: Issue, Valid(input): Valid<EditIssue>) -> laravel::Result<Redirect> {
    update!(issue { ..input }).await?;

    inertia::flash("toast", "Issue updated.")?;

    Ok(redirect!(show, &issue))
}

pub async fn destroy(user: Authenticated<User>, issue: Issue) -> laravel::Result<Redirect> {
    user.authorize(IssuePolicy::delete, &issue).await?;

    issue.delete().await?;

    inertia::flash("toast", "Issue deleted.")?;

    Ok(redirect!(index))
}

async fn assignees() -> laravel::Result<Vec<Assignee>> {
    let users = User::query().order_by(User::name).get().await?;

    Ok(users
        .into_iter()
        .map(|user| Assignee {
            id: user.id,
            name: user.name,
        })
        .collect())
}
