# Issue Tracker (Laravel for Rust)

A small user-management + issue-tracker app built with [Laravel for Rust](https://laravel.com/rust) `0.1.4`, the new Rust edition of Laravel. It uses SQLite, the default Inertia + React + TypeScript + Tailwind frontend, and the framework's built-in session auth, policies, validation and test helpers.

## Features

- **Auth**: register, log in (rate limited, "remember me"), log out. The first account registered becomes an admin; everyone after that is a member.
- **User management** (admins only): list users with their reported/assigned issue counts, create, edit (name, email, role, optional new password), delete. Admins can't demote or delete themselves.
- **Issue tracker**: issues have a title, description, status (`open`, `in_progress`, `closed`), reporter and optional assignee. List with search, status and assignee filters plus pagination; create, view, edit, delete.
- **Permissions** (`IssuePolicy`, `UserPolicy`): any signed-in user can create and view issues; the reporter or assignee can edit; only the reporter can delete; admins can do everything.
- **19 feature tests** covering auth, validation and authorization.

## Running it

Requirements: Rust 1.99+ (`rustup update`), Node.js 22+.

```shell
cp .env.example .env
npm install
cargo run -- key:generate
cargo run -- migrate:fresh --seed   # creates storage/app/database.sqlite with demo data
npm run build
cargo run                           # http://127.0.0.1:8000
```

With the [Laravel CLI](https://laravel.com/rust/docs/installation) installed you can use `laravel migrate`, `laravel dev` (server + queue + Vite hot reload) and so on instead of `cargo run -- …`.

Demo logins from the seeder (password `password` for both):

| Email | Role |
| --- | --- |
| admin@example.com | admin |
| test@example.com | member |

Tests: `cargo test`. Lint: `cargo clippy --all-targets`, `npm run check`, `npm run types:check`.

## Where things live

| Path | What |
| --- | --- |
| `database/migrations/2026_12_02_*` | Adds `users.role`, creates `issues` |
| `src/models/user.rs`, `src/models/issue.rs` | Models, enums (`Role`, `Status`), policies, factories |
| `src/http/handlers/` | `sessions` (login/logout), `registrations`, `issues`, `users` resource handlers |
| `src/routes/web.rs` | Guest routes, then `resource!(issues)` / `resource!(users)` behind `Authenticate` |
| `src/http/middleware/handle_inertia_requests.rs` | Shares the signed-in user and `manageUsers` ability with every page |
| `resources/js/pages/` | `auth/Login`, `auth/Register`, `Issues/*`, `Users/*` React pages |
| `database/seeders/mod.rs` | Demo users and issues |
| `tests/` | `auth.rs`, `issues.rs`, `users.rs` |

## About Laravel for Rust (research notes, Dec 2026)

**What it is.** A full-stack Rust web framework from the Laravel team, announced at laravel.com/rust. It is built on Axum and Tokio and brings Laravel's conventions (routing, ORM, migrations, validation, auth, queues, Inertia) to Rust with compile-time checks. It's MIT-licensed and in **beta** (0.x, first published to crates.io on 2026-11-29; breaking changes are expected before 1.0). Crate: `laravel-rust` (imported as `laravel`). Framework repo: `laravel/rust-framework`; app skeleton: `laravel/rust`.

**Install.** Rust 1.99+, Node LTS and Git, then the Laravel CLI (`curl -fsSL https://laravel.com/install.sh | sh`) and `laravel new my-app --rust`. New apps default to PostgreSQL; switch the Cargo feature to `database-sqlite` or `database-mysql` and change `DATABASE_URL` to use another database. `laravel migrate`, `laravel dev`, `laravel route:list`. Production: `npm run build && cargo run --release` (a single binary, with migrations compiled in).

**Core concepts seen in this app:**

- **Models**: `#[model]` structs with typed column constants (`Issue::status.eq(Status::Open)`), so a wrong column name or type fails to compile. Relationships (`#[belongs_to]`, `#[has_many]`) are never lazy-loaded; you eager-load with `.with(...)`. `create!` / `update!` macros, plus `#[laravel::input(fills = Model)]` structs that block mass assignment.
- **Migrations** are Rust files compiled into the binary, forward-only (no `down`).
- **Routing**: `resource!(issues)` registers the 7 CRUD routes; links are built from handlers (`redirect!(issues::show, &issue)`), so renaming a route is checked by the compiler. Route model binding comes from the handler signature.
- **Validation**: declarative `#[validate(required, max_length(255), unique(User::email))]`. Every input struct must declare who may submit it (`anyone`, `authenticated`, or `authorize(Policy::ability, route("issue"))`).
- **Auth**: session guard, `Auth<User>`, `Authenticated<User>`, `Authenticate` / `RedirectIfAuthenticated` middleware, `#[laravel::auth::page(login)]`. Password and remember-token fields can't be serialized, so they can't leak to the frontend.
- **Authorization**: `#[policy]` impl blocks with `before` hooks; `user.authorize(IssuePolicy::update, &issue)` takes the method itself, so ability names are checked at compile time.
- **Inertia** pages rendered from Rust with `inertia::render("Issues/Show", props! { issue, can })`, flash toasts, and shared props.
- **Testing**: `#[laravel::test]` gives each test an isolated app and database, with helpers such as `acting_as`, `assert_invalid`, `assert_inertia().component(..)` and `assert_database_has`.
- Also in the box (not used here): queues and jobs, durable workflows, scheduling, broadcasting (Reverb), cache, file storage (local/S3), mail/SMS/Slack notifications, social login, feature flags.

**Observations.** The docs ship inside the crate (`docs/*.md`), and new apps include `AGENTS.md` and `.agents/skills/`, so coding agents use the version-matched docs. A clean debug build of the skeleton takes a few minutes; incremental builds take seconds. Performance figures on the landing page (about 18x the requests per second of PHP Laravel, 16 MB vs 134 MB of memory) come from Laravel's own benchmarks and haven't been independently checked.
