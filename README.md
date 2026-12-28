# ai-base-k

ai-base-k is a searchable catalogue for screenshots, design references, guides, and reusable patterns. The first collection focuses on original screenshots with descriptions and provenance.

## Stack

- Laravel for Rust 0.7 with Inertia, React, and TypeScript
- PostgreSQL as the canonical store
- Tailwind CSS 4 and Base UI for the admin interface
- pgvector is the selected vector-search extension; catalogue records and source metadata remain canonical in PostgreSQL

Laravel for Rust is currently beta. Keep its crate version pinned in `Cargo.lock` and check the bundled `.agents/skills/` and framework docs before changing framework APIs.

## Local setup and access

Run the app in WSL with Rust 1.99 or later, Node.js 22.18 or later, a C toolchain for Rust build scripts, a PostgreSQL database with `pgvector`, and the Laravel Rust CLI. `package.json`'s `dev` script starts the web server, queue worker, and Vite together.

1. Copy the example environment file and generate the app key:

   ```sh
   cp .env.example .env
   chmod 600 .env
   laravel key:generate
   npm install
   ```

2. The shared WSL PostgreSQL service is managed by `/home/dimash/docker-dev/compose.yaml` and publishes `127.0.0.1:5433` (container port 5432). Start it and check readiness with:

   ```sh
   docker compose -f /home/dimash/docker-dev/compose.yaml up -d postgres
   docker exec wsl-dev-postgres-1 pg_isready -h 127.0.0.1 -p 5432
   ```

   Read-only inspection on 2026-12-28 found that this shared service currently has the `dev` role and `dev` database, no `ai_base_k` database, and no available `vector` extension. WSL port `127.0.0.1:5432` is not listening. Do not run this app's migrations against the shared `dev` database. A dedicated `ai_base_k` database with `pgvector` must be provisioned before app migrations can run. Set `DATABASE_URL` in `.env` to that database on `127.0.0.1:5433`, for example `postgres://dev@127.0.0.1:5433/ai_base_k` if the dedicated database is owned by the `dev` role. Put any required password only in `.env`. For the local WSL edge proxy, set `SERVER_HOST=0.0.0.0` so its Docker container can reach the app on port 8000; keep `APP_URL=http://localhost:8000` for the local app URL.

3. After the dedicated `ai_base_k` database and `pgvector` are available, migrate and create the first administrator:

   ```sh
   laravel migrate
   laravel admin:create
   ```

   `admin:create` prompts for the administrator name, email, and password. Passwords must contain at least 16 characters. The default seeder creates no user, so there is no seeded administrator account. Store the password in a local password manager. The `.env` file holds local application secrets; keep its permissions private and confirm Git ignores it with `git check-ignore -v .env`.

4. Start the app and stop all three development processes with Ctrl+C:

   ```sh
   npm run dev
   ```

   Keep `APP_URL=http://localhost:8000` for MCP and direct local use. Stop the app, queue worker, and Vite together with Ctrl+C. The PostgreSQL service is shared by other local projects; stop it with `docker compose -f /home/dimash/docker-dev/compose.yaml stop postgres` only when no other project needs it.

### MCP connection

The Streamable HTTP endpoint is `/api/mcp`. Configure the local MCP client to connect to `http://localhost:8000/api/mcp` and send the `Authorization: Bearer <token>` header. Generate a private token with `openssl rand -hex 32`, then put it in `MCP_ACCESS_TOKEN` in `.env`; the service rejects tokens shorter than 32 characters. Keep the token and `.env` values in local secret storage. If a browser-based MCP client sends an `Origin` header, add that exact origin to the comma-separated `MCP_ALLOWED_ORIGINS` value. The original image endpoint returned by MCP uses the same bearer token.

Semantic indexing uses the Laravel AI embeddings provider with a 1536-dimension vector column. The example selects `AI_EMBEDDINGS_PROVIDER=openai` and `text-embedding-3-small`; put the provider key in the ignored local `.env`. Without a working embeddings provider, exact text and metadata search remain available, while semantic indexing reports unavailable. The vector table is separate from the canonical reference records.

On this WSL host, Windows resolves `aibasek.local` to `127.0.0.1`. A host-specific nginx edge vhost at `/home/dimash/docker-dev/nginx/edge.conf` forwards it to WSL port 8000; a hostname certificate and its revocation list are under `/home/dimash/docker-dev/certs/`. Windows normal TLS validation and the HTTP-to-HTTPS redirect pass. No app process currently listens on port 8000, so `/`, `/login`, and `/admin` return HTTP 502; app identity, login, and unauthenticated `/admin` behavior remain unverified. The Windows root store trusts the local development CA; the WSL system CA bundle does not yet include it. Project Manager will route [QA #6](https://github.com/dimashatalov/ai-base-k/issues/6) for an independent retest after a runnable app and database are available. The public Cloudflare tunnel remains user-configured.

The repository ignores `.env`; confirm locally with `git check-ignore -v .env`. Do not put credentials in this README, tracked files, GitHub issues, or Project cards.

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
