# ai-base-k

ai-base-k is a searchable catalogue for screenshots, design references, guides, and reusable patterns. The first collection focuses on original screenshots with descriptions and provenance.

## Stack

- Laravel for Rust 0.7 with Inertia, React, and TypeScript
- PostgreSQL as the canonical store
- Tailwind CSS 4 and Base UI for the admin interface
- pgvector is the selected vector-search extension; catalogue records and source metadata remain canonical in PostgreSQL

Laravel for Rust is currently beta. Keep its crate version pinned in `Cargo.lock` and check the bundled `.agents/skills/` and framework docs before changing framework APIs.

## Local setup

Requirements: Rust 1.99 or later, Node.js 22.18 or later, a C toolchain for Rust build scripts, and PostgreSQL. The Laravel Rust starter defaults to PostgreSQL and starts the web app, queue worker, and Vite together.

```sh
cp .env.example .env
npm install
laravel migrate
laravel admin:create
laravel dev
```

`laravel admin:create` prompts for the initial administrator name, email, and password. It does not create a default account. Keep `.env` local; it contains the application key and database settings.

The app is intended to run in WSL. `http://aibasek.local` is the target local hostname; the proxy/port mapping for this Rust app still needs to be configured. The future Cloudflare tunnel for MCP is a separate deployment step.

## Checks

```sh
npm run types:check
npm run check
npm run build
cargo fmt --check
cargo clippy --all-targets
cargo test
```

Use the matching project skills and versioned docs bundled with `laravel-rust` before changing application APIs. Do not copy secrets into GitHub issues, project cards, or tracked files.
