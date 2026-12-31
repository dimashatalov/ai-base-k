# ai-base-k

ai-base-k is a searchable catalogue for screenshots, design references, guides, and reusable patterns. The first collection focuses on original screenshots with descriptions and provenance.

## Stack

- Laravel for Rust 0.7 with Inertia, React, and TypeScript
- PostgreSQL as the canonical store
- Tailwind CSS 4 and Base UI for the admin interface
- pgvector is the selected vector-search extension; catalogue records and source metadata remain canonical in PostgreSQL

Laravel for Rust is currently beta. Keep its crate version pinned in `Cargo.lock` and check the bundled `.agents/skills/` and framework docs before changing framework APIs.

## Local setup and access

Run the app in WSL with Rust 1.99 or later, Node.js 22.18 or later, a C toolchain for Rust build scripts, a PostgreSQL database with `pgvector`, and the Laravel Rust CLI. `package.json`'s `dev` script starts the web server, queue worker, and Vite together. On this host, the app server can instead run in the configured Rust container so host-side C build tools are not required.

1. Copy the example environment file and generate the app key:

   ```sh
   cp .env.example .env
   chmod 600 .env
   laravel key:generate
   npm install
   ```

2. The shared WSL PostgreSQL service remains on `127.0.0.1:5433` for other local projects. Do not run ai-base-k migrations against its shared `dev` database. This host uses a separate PostgreSQL 18 + `pgvector` container, bound only to `127.0.0.1:5434`, with a dedicated `ai_base_k` database, user, and persistent Docker volume. Its local-only definition is `/home/dimash/docker-dev/ai-base-k/compose.yaml`. Start the database and check readiness with:

   ```sh
   docker compose --project-name ai-base-k --env-file /home/dimash/docker-dev/ai-base-k/.env --file /home/dimash/docker-dev/ai-base-k/compose.yaml up -d postgres
   docker exec ai-base-k-postgres pg_isready -h 127.0.0.1 -p 5434
   ```

   Start the local Ollama service for semantic search and embeddings:

   ```sh
   docker compose --project-name ai-base-k --env-file /home/dimash/docker-dev/ai-base-k/.env --file /home/dimash/docker-dev/ai-base-k/compose.yaml up -d ollama
   ```

   Set `DATABASE_URL` in the ignored `.env` to `postgres://ai_base_k:<local-password>@127.0.0.1:5434/ai_base_k`. The generated password is kept in the mode-600 local files `/home/dimash/docker-dev/ai-base-k/.env` and the project's ignored `.env`; do not copy it into tracked files or reports. Set `AI_EMBEDDINGS_PROVIDER=ollama`, `OLLAMA_URL=http://127.0.0.1:11435/v1`, and `OLLAMA_EMBEDDING_MODEL=nomic-embed-text:v1.5`. Keep `SERVER_HOST=0.0.0.0` so the WSL edge proxy can reach port 8000, and keep `APP_URL=http://localhost:8000` for direct local and MCP use.

3. After the dedicated `ai_base_k` database and `pgvector` are available, migrate, rebuild derived vectors, and create the first administrator:

   ```sh
   laravel migrate
   laravel references:embeddings:reindex
   laravel admin:create
   ```

   `references:embeddings:reindex` processes references in ID order and can be rerun after a provider failure. The dimension migration discards only derived vectors; the canonical reference records and source images remain intact. `admin:create` prompts for the administrator name, email, and password. Passwords must contain at least 16 characters. The default seeder creates no user, so there is no seeded administrator account. Store the password in a local password manager. The `.env` file holds local application secrets; keep its permissions private and confirm Git ignores it with `git check-ignore -v .env`.

4. For a native full-stack development session, start the app, queue worker, and Vite with:

   ```sh
   npm run dev
   ```

   On this host, the backend can be started and stopped independently through the local Compose service:

   ```sh
   docker compose --project-name ai-base-k --env-file /home/dimash/docker-dev/ai-base-k/.env --file /home/dimash/docker-dev/ai-base-k/compose.yaml up -d app
   docker compose --project-name ai-base-k --env-file /home/dimash/docker-dev/ai-base-k/.env --file /home/dimash/docker-dev/ai-base-k/compose.yaml stop app
   docker compose --project-name ai-base-k --env-file /home/dimash/docker-dev/ai-base-k/.env --file /home/dimash/docker-dev/ai-base-k/compose.yaml stop ollama
   ```

   The frontend assets are served from `public/build`; run `npm run build` after frontend changes. Keep `APP_URL=http://localhost:8000` for MCP and direct local use. Do not stop the separate shared PostgreSQL service as part of this app's lifecycle.

### MCP connection

The Streamable HTTP endpoint is `/api/mcp`. Configure the local MCP client to connect to `http://localhost:8000/api/mcp` and send the `Authorization: Bearer <token>` header. `MCP_ACCESS_TOKEN` remains available for the reference catalogue tools; generate it with `openssl rand -hex 32` and keep it in `.env` or local secret storage. If a browser-based MCP client sends an `Origin` header, add that exact origin to the comma-separated `MCP_ALLOWED_ORIGINS` value. The original reference-image endpoint uses the same bearer token.

TaskBoard tools require a user-bound credential with the `taskboard:mcp` scope. Sign into the admin app, open **MCP access** from the navigation, create a named token, and copy it when it appears; the plaintext is shown once. Configure the MCP client with that token as its bearer token. A shared `MCP_ACCESS_TOKEN` does not identify a TaskBoard user and cannot grant project access. The TaskBoard token follows the signed-in user and checks current active project membership and project role on every call; revoke it from the MCP access page to stop it working. Keep both token types out of tracked files and issue comments.

Before creating, editing, moving, or deleting a project task, call `taskboard.context.list` for that project and read every page until `has_more` is false. Treat those cards as project overview and instructions. They are context, not ordinary tasks; never assign them, set priority/status, or include them in task counts. TaskBoard pages use opaque cursors and return stable `column_key` values; attachment uploads accept PNG, JPEG, WebP, GIF, PDF, TXT, and MD files up to 10 MiB each. Raster images are limited to 8192 pixels on either side and 12 megapixels, and decoding uses a 64 MiB allocation budget. Attachment reads return the original file and a separate image preview when one exists.

Semantic indexing uses the free local Ollama model `nomic-embed-text:v1.5` and a separate 768-dimension pgvector table. The app sends `search_document:` inputs while indexing and `search_query:` inputs while searching, as required by the model. The project-specific Ollama service listens on `127.0.0.1:11435` and does not require an external provider key. After applying the dimension migration, or after restoring an empty derived index, run `laravel references:embeddings:reindex` to rebuild vectors from the canonical references. If Ollama is unavailable, exact text and metadata search remain available while semantic search reports unavailable.

On this WSL host, `aibasek.local` resolves to `127.0.0.1`. The exact-name nginx edge vhosts in `/home/dimash/docker-dev/nginx/edge.conf` forward only this hostname to WSL port 8000; the existing catch-all, dsbooking, and n8n vhosts remain separate. The `aibasek.local` certificate and CRL are under `/home/dimash/docker-dev/certs/`. On 2026-12-28, `nginx -t` passed and the current WSL connectivity checks showed HTTP `/login` returning 301 to HTTPS, HTTPS `/` returning 302 to `/admin`, `/login` returning 200 with the `ai-base-k` identity marker, and unauthenticated `/admin` returning 302 to `https://aibasek.local/login`. Those HTTPS route checks used `curl -k` only to test connectivity and do not establish normal TLS acceptance. A previous DevOps run reported that Windows `curl.exe` default validation returned `ssl_verify=0`, but QA has not independently verified normal TLS in the intended Windows trust context. The current WSL default-trust `curl` fails with verify result 20 because the local development CA is absent from its trust bundle, and this WSL session has no Windows `curl.exe` or PowerShell interop. Keep normal TLS acceptance pending until QA #6 confirms it with default trust. The public Cloudflare tunnel remains user-configured.

The repository ignores `.env`; confirm locally with `git check-ignore -v .env`. Do not put credentials in this README, other tracked files, or Project context cards. Issue #1 explicitly authorizes the single-user application login credential on the separate access issue #8 only. Keep MCP tokens, `.env` values, private keys, and all unrelated credentials out of GitHub.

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
