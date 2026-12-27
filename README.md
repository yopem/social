# Yopem Social

Set up self-hosted workspaces for social publishing. This version supports
workspace management and optional sign-in. It does not publish posts.

![Yopem Social preview](./preview.png)

## Features

### Workspaces

Create a workspace for each project and rename it as the project changes.

### Optional sign-in

Run Social on a trusted network or require sign-in through Yopem Accounts.

## Tech Stack

- **Backend**: Laravel for Rust 0.4
- **Frontend**: Inertia.js v3, React, and TypeScript
- **UI**: Yopem UI and StyleX
- **Database**: PostgreSQL
- **Authentication**: Optional Yopem Accounts sign-in via OIDC
- **Build tools**: Cargo, Vite Plus, and pnpm

## Prerequisites

### For Local Development

- Git and the Rust toolchain in `rust-toolchain.toml`
- [Vite Plus](https://viteplus.dev/) and the Node.js and pnpm versions in `package.json`
- A dedicated PostgreSQL database

### For Docker Setup

- Docker Engine with Docker Compose

## Installation

### Local Development Setup

```sh
git clone https://github.com/yopem/social.git
cd social
```

Use Rust from `rust-toolchain.toml`, Node.js and pnpm from `package.json`,
Vite Plus, and a local PostgreSQL database.

1. Copy `.env.example` to `.env`. Set `DATABASE_URL` to your local database.
2. Run `vp install --frozen-lockfile` and `pnpm exec lefthook install`.
3. Run `cargo run -- key:generate` to set a local app key.
4. Run `cargo run -- migrate` against the local database. With `AUTH_MODE=off`,
   run `cargo run -- db:seed` to create the first workspace if none exists.
   With `AUTH_MODE=true`, the first successful sign-in creates it.
5. Run `vp run dev`. Open <http://localhost:8000>. To use a different
   port, set `APP_PORT` in `.env`.

### Docker Setup

Use a separate `.env` with `APP_ENV=local`, a new `APP_KEY`, and a unique
`POSTGRES_PASSWORD` from `openssl rand -hex 32`. Compose sets `DATABASE_URL`
for its own database. Check the project and database before migration.

```sh
docker compose build app worker scheduler
docker compose up -d --wait db
docker compose run --rm --no-deps app migrate
docker compose up -d --wait app worker scheduler
```

With `AUTH_MODE=off`, run `docker compose run --rm --no-deps app db:seed`
if you want to create the first workspace before opening the app.

Open `APP_URL`. Only the HTTP port binds to host loopback. Check `/health` or `/up`
for liveness and `/ready` for database access. Run `docker compose down` to
stop the services and keep the database volume.

Run one scheduler per deployment. The worker uses the database queue.
After a release, rebuild and replace all three services. Keep `APP_KEY`
unchanged. Check `docker compose logs worker scheduler` for startup errors.
The scheduler does not publish posts until publishing tasks are available.

## Environment Variables

Use `.env.example` as a template. Keep `.env` out of Git. Set `APP_URL`
to the browser origin, generate `APP_KEY` once, and check `DATABASE_URL`
before you run migrations.

### Preview link logs

A preview token gives access to draft text. Keep Laravel request logs off with
`LOG_LEVEL=info,laravel::request=off`. Apply this setting to existing `.env`
files too. Before you enable preview sharing, remove the token from URLs in
proxy access logs and request traces. For `/preview/*`, record the route as
`/preview/{token}` or omit the URL. Check your logs with a test link.

### Sign in with Accounts

`AUTH_MODE=off` does not require sign-in. Use this mode only on a trusted
network.

To require sign-in for the account page, set `AUTH_MODE=true` and configure
`OIDC_CLIENTS_CLIENT_ID` and
`OIDC_CLIENTS_CLIENT_SECRET` in the server environment. The
Accounts registration must allow the exact value of
`OIDC_REDIRECT_URI`, such as `http://localhost:8000/auth/callback`.
Do not commit client credentials.

### Analytics

Analytics is off by default. Set `PUBLIC_ANALYTICS_ENABLED=true` and set
`PUBLIC_ANALYTICS_PRIVACY_URL` to an HTTPS privacy notice for both the asset
build and the server. For Google Analytics 4, set `PUBLIC_GA_MEASUREMENT_ID`
and the server-only `GA_MEASUREMENT_PROTOCOL_SECRET`. For Umami Cloud, set
`PUBLIC_UMAMI_WEBSITE_ID` and
`PUBLIC_UMAMI_SCRIPT_URL=https://cloud.umami.is/script.js`. Rebuild assets
with `vp run build:ssr` after public settings change. Other Umami origins are
not supported.

Visitors can accept, reject, or withdraw consent. Social sends only the welcome
page view to its own server, which relays it to configured providers. Social does
not send page URLs, query strings, or referrers from the browser. The server
uses a session-scoped identifier for Google Analytics. Configure provider
privacy settings and disclose this processing in the privacy notice.

## Usage

Select **Workspaces** on the welcome page. Create a workspace and check
that it appears in the list.

## Starter Template

Shared Laravel Rust code comes from [yopem/starter](https://github.com/yopem/starter).
Follow its consumer sync and browser smoke test instructions when you change
shared code. Keep this app’s routes, data, and access rules local.

## Available Commands

| Command | Purpose |
| --- | --- |
| `vp run dev` | Start local development servers. |
| `vp run build:ssr` | Build browser and server assets. |
| `vp run ssr` | Start the internal rendering server. |
| `vp run check` | Check formatting and lint rules. |
| `vp run types:check` | Check TypeScript types. |

### Production assets

Run `vp run build:ssr` to build the browser and SSR assets. Run `vp run ssr`
alongside Laravel on the same host. The SSR listener binds to loopback. Do not
publish its port. Use the Laravel origin for the site and its assets.

Set `APP_URL` to the public HTTPS URL, set `APP_DEBUG=false`, and use
`AUTH_MODE=true` if the site requires sign-in. Set rate limits at the edge.
If you use a reverse proxy, pass the client IP and trust only the proxy
addresses in `src/app.rs`. If you run more than one instance, use a shared
cache for the application rate limits. Enable HSTS with `includeSubDomains`
at the edge only after you verify HTTPS on the host and its subdomains.

### Checks

Run `vp run check`, `vp run types:check`, and
`pnpm exec react-doctor . --scope full --verbose`. Run `cargo fmt -- --check`
and `cargo clippy --all-targets --locked -- -D warnings` for Rust.

Git hooks check staged files for commits and committed files for pushes to
`origin`. Run React Doctor in a clean checkout before Cargo creates build
artifacts. Use a disposable test database for HTTP tests.

## License

[GNU Affero General Public License v3.0 or later](LICENSE)
(`AGPL-3.0-or-later`).
