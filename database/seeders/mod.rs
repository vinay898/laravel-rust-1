use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Issue, Role, Status, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let admin = create!(User::factory() {
        name: "Admin User",
        email: "admin@example.com",
        role: Role::Admin,
    })
    .await?;

    let member = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    create!(Issue {
        title: "Login page shows a blank screen on Safari",
        description: "Reproducible on Safari 18 after clearing cookies.",
        status: Status::Open,
        reporter: &member,
        assignee_id: admin.id,
    })
    .await?;

    create!(Issue {
        title: "Add CSV export to the issue list",
        description: "Product wants a quick way to export issues for the weekly report.",
        status: Status::InProgress,
        reporter: &admin,
        assignee_id: member.id,
    })
    .await?;

    create!(Issue {
        title: "Typo in the welcome email",
        description: "\"Wellcome\" should be \"Welcome\".",
        status: Status::Closed,
        reporter: &admin,
    })
    .await?;

    Ok(())
}
