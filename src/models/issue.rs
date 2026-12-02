use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Open,
    InProgress,
    Closed,
}

#[model]
pub struct Issue {
    pub id: i64,
    pub title: String,
    pub description: String,
    #[default]
    pub status: Status,
    pub reporter_id: i64,
    pub assignee_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub reporter: BelongsTo<User>,
    #[belongs_to]
    pub assignee: BelongsTo<Option<User>>,
}

pub struct IssuePolicy;

#[policy]
impl IssuePolicy {
    fn before(user: &User) -> Option<bool> {
        user.is_admin().then_some(true)
    }

    pub fn update(user: &User, issue: &Issue) -> bool {
        user.id == issue.reporter_id || Some(user.id) == issue.assignee_id
    }

    pub fn delete(user: &User, issue: &Issue) -> bool {
        user.id == issue.reporter_id
    }
}

#[factory(Issue)]
pub struct IssueFactory;

impl IssueFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Issue> {
        create!(Issue {
            title: fake.sentence(),
            description: fake.paragraph(),
            reporter: User::factory(),
        })
    }
}
