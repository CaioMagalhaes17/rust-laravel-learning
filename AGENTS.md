# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Context and Architecture

This project is for learning Rust and Domain-Driven Design (DDD), not for production use. It models a road passenger transport agency, with domain concepts such as buses, cities, and itineraries.

The backend is organized around DDD:

- `src/domain/enterprise/` — Business entities, value objects, and rules. Independent of Laravel, HTTP, and the database.
- `src/domain/application/` — Use cases, repository ports, and adapters that coordinate domain operations. Independent of Laravel, HTTP, and the database.
- `src/infra/` — Laravel integration, HTTP handlers, persistence implementations, and other external integrations.

Dependencies point inward: `infra` can depend on `domain/application` and `domain/enterprise`; `domain/application` can depend on `domain/enterprise`; `domain/enterprise` does not depend on application or infrastructure. Repository and adapter implementations live in `infra` and fulfill the ports declared in `src/domain/application/`.

## Project Layout

- `src/domain/enterprise/` — Entities, value objects, and domain rules.
- `src/domain/application/` — Use cases, repository ports, and adapters.
- `src/infra/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/infra/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/infra/http/handlers/` — Request handlers organized by resource.
- `src/infra/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/infra/models/` — Database models and factories.
- `src/infra/config/` — Application configuration structs.
- `src/infra/console/` — Console commands.
- `src/infra/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection. Repository ports and adapters belong in `src/domain/application/` when a use case needs them; implementations belong in `src/infra/`. Do not add unused wrappers. Use comments sparingly—only for a non-obvious _why_, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
