# Laravel Rust Agent Instructions

| Profile        | Choice                                                                       |
| -------------- | ---------------------------------------------------------------------------- |
| Repository     | One Laravel application; Cargo and pnpm; no monorepo                         |
| Backend        | Laravel for Rust; Laravel models, migrations, and resource handlers          |
| Frontend       | Inertia v3, React, TypeScript, Vite Plus, and Yopem UI                       |
| Navigation     | Laravel URL routes; SSR for public pages, SPA for authenticated pages        |
| Validation     | Typed Laravel validation; focused tests, lint, format, and typecheck         |
| Authentication | App-owned `AUTH_MODE`; custom Yopem Accounts SSO, not starter auth           |
| Deployment     | One Laravel web application with same-origin Inertia assets and internal SSR |

## Scope and priority

### Instruction scope

- Read the closest project-specific `AGENTS.md` before changing code.
- If a user asks to update `AGENTS.md` only, edit only `AGENTS.md`. Do not
  change source files, dependencies, lockfiles, or generated files.

### Code discovery

- Before code search, use Code Index MCP (`code-index-mcp`). Select the project
  with `set_project_path` and check `get_settings_info`.
- Keep its file watcher off. Set `enabled: false` with `configure_file_watcher`,
  select the same project again, and verify `active: false` with
  `get_file_watcher_status` before building a deep index.
- Use `search_code_advanced` and `find_files` for code context. Follow pagination
  with `start_index` when `has_more` is true. Use `refresh_index` for a stale
  file index.
- Build a deep index only when symbol data is needed, with `max_workers: 1`.
  Use `get_file_summary` and `get_symbol_body` for focused symbol context.
- If required files are absent from the index or the server is unavailable,
  use native search and state the reason.

### Change and document limits

- Inspect existing callers, types, and configuration before editing.
- Make the smallest complete change. Reuse existing code before adding helpers,
  abstractions, dependencies, or configuration.
- Preserve unrelated user changes. Never reset, delete, or overwrite them.
- Only `AGENTS.md`, `README.md`, and `LICENSE.md` may be committed as
  Markdown files in application repositories. Put detailed plans and working
  documents in gitignored `docs/`.
  Keep `README.md` focused on project overview, setup, usage, and license.
- Preserve the project's license. Do not add or change a license without an
  explicit request.

### License

- For new applications, use the GNU Affero General Public License v3.0 or later
  (`AGPL-3.0-or-later`). Put the full text in a root `LICENSE` file and set the
  license in `Cargo.toml` to `AGPL-3.0-or-later`. Keep existing package license
  fields consistent.

## Readability contract

### Names and workflow structure

- Optimize code for the maintainer who reads it, not for the fewest lines.
  Keep correctness, security, and runtime boundaries intact.
- Use business names for modules, functions, inputs, and results. Avoid broad
  names such as core, manager, processor, or operations when a specific name
  exists.
- Write business workflows in execution order. Use ordinary Rust and
  TypeScript for straightforward calculations and choices. Prefer explicit
  errors and dependencies. Avoid nested callbacks when sequential code is
  easier to follow. Use suitable time types and validate boundary values.
- Use a named input object when several arguments have the same type, or
  when callers cannot tell what each argument means.
- Keep page data and writes behind Laravel routes. Keep rendering
  components free of persistence details. Hooks own focused interactive
  workflows, not all page responsibilities.

### Contracts and review

- Use typed Laravel inputs and explicit Inertia props as page contracts.
  Keep TypeScript props aligned with Rust responses. Use OpenAPI for supported
  JSON APIs when required. TypeScript types do not validate runtime data; keep
  validation at boundaries.
- Explain non-obvious state transitions, retry rules, and idempotency
  decisions with short comments. Do not comment obvious syntax.
- Before completion, trace one changed workflow from its entrypoint to its
  result. Remove unclear names, needless forwarding, and hidden dependencies
  on that path.
- When the project has a user-approved reference workflow, read its files
  before changing a similar workflow. Follow its naming, dependency, and
  control-flow patterns. Do not call an example approved without user review.
  If none exists, propose one small existing workflow for review; do not
  refactor unrelated code to create an example.

## General scope

- These instructions define a reusable stack, not a product specification.
- Get product requirements, roles, integrations, and release scope from the
  current project and user request. Do not assume a product domain, login
  method, subject fields, or client identifier.
- Add optional services and dependencies only when the requested feature needs
  them. Do not add AI, email, storage, queues, payments, or background jobs in
  advance.

## Standard stack

### Runtime and application layers

- Use compatible versions of Rust, `laravel-rust`, React, Inertia v3, and
  Vite Plus. Use Laravel for routing, request validation, database access,
  sessions, queues, and response assembly. Read the docs bundled with the installed
  crate; do not infer APIs from Laravel PHP or other Rust frameworks.
- Use Vite Plus with pnpm. Pin Node.js and pnpm, set `packageManager` to
  `pnpm@<version>` in the root `package.json`, and commit one `pnpm-lock.yaml`.
  Keep ESM and use the Node.js version supported by the pinned Laravel/Vite
  Plus setup. Keep the scaffold's documented SSR entry point and runtime.
- Use Inertia React for navigation, page props, and forms. Use Vite Plus for
  builds and frontend checks. Use StyleX and source-owned Yopem UI components
  built on Base UI. Follow semantic tokens and SSR-safe theme rules.
- Ship a PWA with a web manifest, service worker, install icons, and offline
  fallback. Use `vite-plugin-pwa` with the pinned Vite Plus build.
- Keep Inertia on Laravel web routes. Add ordinary JSON HTTP endpoints only
  for clients or integrations that need them, not as a second path for pages.

### Data and integrations

- Use Laravel models and migrations with PostgreSQL for new shared deployments.
  Preserve the configured database in existing apps. Use Redis only when a
  requested feature needs it and the installed driver supports it.
- Use shared Yopem Accounts with OIDC. Do not deploy a separate issuer.
- Use Cloudflare R2 through its S3-compatible API for uploads and Cloudflare
  Email Sending through SMTP for mail, only when needed.
- Use Laravel's supported durable queues, workflows, and scheduler when needed.
  Use the Rust `image` crate for requested image processing.
- Keep AI and payments server-only. Verify provider SDKs or HTTP contracts
  before use. Use hosted checkout and never collect card data.
- Use one client analytics module for Google Analytics 4 and Umami.

### Validation and build tools

- Validate request bodies and query parameters with Laravel typed inputs.
  Validate configuration and external data at their Rust boundaries.
- Use Cargo, rustfmt, and Clippy for Rust and Vite Plus with the shared Yopem
  lint and format presets for TypeScript. Use the application typecheck script.

### Runtime and tool compatibility

- Confirm versions, command options, integration APIs, and feature flags
  before setup or upgrades. Keep Rust dependencies and secret configuration
  out of browser bundles. Do not change global tool installations without
  approval. Report unsupported integrations instead of adding fallback tools.

## Rust version policy

- Follow the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
  for Rust code and API design. Apply platform-specific rules only when their
  stated scope matches the project. Resolve conflicts with existing project
  requirements and report them; do not silently weaken safety or checks.
- Pin a tested Rust toolchain with `rust-toolchain.toml` and commit `Cargo.lock`
  for applications. Keep `laravel-rust` and integration dependencies
  compatible with that toolchain and each other.
- Read documentation for pinned releases before selecting APIs. Verify security
  updates and integration support before upgrades. Report unsupported required
  integrations instead of inventing APIs or silently changing the stack.

## Tooling and configuration

- Use caret ranges (for example, `^1.2.3`) for registry dependencies in
  `package.json`. Do not pin them to exact versions.
  Commit lockfiles to record exact resolved versions for reproducible builds.
- Use caret ranges for crate dependencies in `Cargo.toml` too.

### Configuration ownership

- Put frontend `package.json`, `tsconfig.json`, `vite.config.ts`, and `ui.json`
  in the repository root. Use `vite.config.ts` for Laravel, Inertia and StyleX
  build settings and `@yopem/oxlint-config` and `@yopem/oxfmt-config`.
  Do not create separate Oxlint or Oxfmt configuration files.
- Cargo manifests own Rust dependencies. `rust-toolchain.toml` owns the toolchain.
- Read actual scripts before running them. Do not assume a scaffold command
  exists or call a root task recursively from a leaf.

### Shared presets and rule support

- Use compatible shared configs, `@yopem-ui/oxlint-plugin`, React Doctor rules,
  and React Compiler tooling. Verify type-aware lint, plugin registration,
  and overrides with accepted and rejected examples. Report missing support.
- Prohibit `useEffect`, `useCallback`, and `useMemo`. Check that the configured
  rules enforce imports and calls; memoization warnings alone do not.

### Format and TypeScript policy

- Keep one format policy: no semicolons, double quotes, 80-column lines,
  trailing commas, and import ordering through the shared format preset.
- Use compatible `@yopem/typescript-config/base` or `/react` presets. Keep
  strict types and browser/server import boundaries. Add runtime globals only
  to code that runs on that runtime. A typecheck does not emit declarations.

### Lint suppression: last resort only

- Read the exact diagnostic and fix its cause. If no correct code change can
  satisfy a rule, document why. Limit the exception to the exact rule and
  affected line with a supported Oxlint directive. Never use file-wide,
  block-wide, or rule-free disables. Rerun lint and the affected checks.

### Package manager migration

- If the app or starter still uses npm, migrate it to Vite Plus with pnpm.
  Do not keep npm as a fallback. If it does not use Vite Plus yet, review
  `vp help migrate` and run `vp migrate` from the project root. Preserve
  Laravel, Inertia, and StyleX integration settings.
- Pin pnpm in `packageManager` before you import the existing lockfile.
  Do not declare workspace packages for the standalone app. Run
  `pnpm import` if a legacy lockfile exists and no pnpm lockfile exists.
  Keep the old lockfile until the import succeeds, then remove it. Use
  `vp install` to complete dependency setup. Keep only `pnpm-lock.yaml`.
- Replace npm and npx invocations in scripts, CI, Dockerfiles, and docs.
  Use `vp run` for project scripts, `vp install` for installation, and
  `pnpm exec` for tools installed in the project. Move package manager
  overrides to the supported pnpm config and verify the Vite Plus Vite alias.
  Rerun a frozen install, lint, format, typecheck, and the relevant app build.

### Command patterns

Read the owning scripts before running these commands. Run frontend commands
from the repository root.

| Task                           | Command                                                                                                  |
| ------------------------------ | -------------------------------------------------------------------------------------------------------- |
| Install frontend dependencies  | `vp install` locally; `vp install --frozen-lockfile` in CI                                               |
| Check frontend lint and format | `vp run check`; use `vp run check:fix` only to apply intended fixes                                      |
| Typecheck frontend             | `vp run types:check`                                                                                     |
| Build client assets only       | `vp run build`                                                                                           |
| Build client and SSR assets    | `vp run build:ssr`                                                                                       |
| Check Rust formatting          | `cargo fmt -- --check`                                                                                   |
| Lint Rust                      | `cargo clippy --all-targets --locked`                                                                    |
| Run focused Rust tests         | `cargo test <filter>`                                                                                    |
| Run Laravel commands           | `laravel <command>` (for example `route:list`, `list`, or `migrate`); fallback: `cargo run -- <command>` |

Run lint, format, typecheck, and affected tests as described in Validation
workflow. After dependency changes, install from the updated lockfile.
Confirm the target before migrations, seeds, or deployment.

## Repository layout

Use Laravel's application layout in the repository root. Keep the existing layout
unless the task requires migration. Match the installed version's skeleton.

### Laravel starter layout

This tree follows the official Laravel for Rust `0.x` starter, with this
project’s kebab-case names under `resources/js/`. Check the skeleton and
skills for the installed version before you add a path. Keep the Laravel
app at the repository root.

```text
.
├── .agents/skills/                      Laravel framework skills
├── .env.example                         environment defaults
├── AGENTS.md
├── README.md
├── LICENSE                              application license
├── Cargo.toml
├── build.rs                             migration change tracking
├── rustfmt.toml
├── package.json                         frontend dependencies and commands
├── pnpm-lock.yaml
├── tsconfig.json                        TypeScript config, not application code
├── vite.config.ts                       Vite Plus config, not application code
├── src/
│   ├── main.rs                          executable entry point
│   ├── lib.rs                           application modules and seeders
│   ├── app.rs                           routing, middleware, and bindings
│   ├── config/                          typed configuration
│   ├── routes/                          web.rs, api.rs, channels.rs
│   ├── http/
│   │   ├── handlers/                    handlers grouped by resource
│   │   └── middleware/
│   │       └── handle_inertia_requests.rs
│   ├── models/                          models, policies, and factories
│   ├── console/mod.rs                   commands and schedule
│   ├── events/
│   ├── listeners/
│   └── testing.rs                       test application setup
├── database/
│   ├── migrations/                      forward-only Rust migrations
│   ├── schema/                          schema dumps when used
│   └── seeders/mod.rs
├── resources/
│   ├── css/app.css                       stylesheet entry point
│   ├── js/
│   │   ├── app.tsx                       Inertia entry point
│   │   ├── pages/
│   │   │   ├── welcome.tsx
│   │   │   └── error.tsx
│   │   └── welcome/artwork.tsx           starter page artwork
│   └── views/app.html                   Inertia root HTML view
├── public/                              static files, not JS/TS source
├── storage/                             local app data and logs
└── tests/                               Laravel Rust feature tests
```

### Add paths only when needed

- Keep all Laravel application JavaScript and TypeScript source in
  `resources/js/`, including browser setup, components, and any custom SSR
  entry point. Use `pages/` for Inertia pages, `layouts/` for layouts,
  `components/` for reusable UI, `components/ui/` for copied Yopem UI,
  `types/` for shared types, and `lib/` for browser-safe setup. Keep styles
  in `resources/css/` and HTML templates in `resources/views/`.
- Keep `package.json`, `pnpm-lock.yaml`, `tsconfig.json`, and
  `vite.config.ts` at the root as in the starter. Do not put application
  source in root tool files, `public/`, or generated `bootstrap/ssr/`.
- Use `src/actions/` for domain workflows, `src/jobs/` and `src/workflows/`
  for background work, `src/services/` for integrations, and `src/support/`
  for shared Rust types. Put mail in `src/mail/`, notifications in
  `src/notifications.rs` or `src/notifications/`, and flags in
  `src/features.rs`. Put one-off validation rules with the handler and
  reusable rules in `src/rules.rs` or `src/rules/`.
- Add project tool and deploy files at the root only when needed, for
  example `rust-toolchain.toml`, `ui.json`, `lefthook.yml`, `Dockerfile`,
  and `docker-compose.yml`. Keep working notes in ignored `docs/`.

### Ownership and configuration

- Keep routes, models, migrations, Inertia pages, builds, and public assets
  together in the repository root. Do not split them into an API app and a frontend app.
- Do not add `apps/`, `packages/`, or a second workspace to this profile.

### Domain modules

- Use Laravel's layer folders and business names within each layer. Keep each
  model's policy, factory, and model-specific enums in its model file.
- Use the Laravel Inertia folders under `resources/js/`: `pages/` for page
  composition, `components/` for reusable UI, `components/ui/` for copied
  primitives, and `layouts/` and `types/` for shared layouts and types. Keep
  page-only code with the page. Group related pages by resource inside
  `pages/`. Do not add a separate `features/` tree.

### Processes and origins

- Serve Laravel web pages, asset URLs, auth callbacks, webhooks, and public
  JSON APIs from one public origin. Keep the Inertia SSR listener internal.
  Do not expose it as a second web app.
- Preserve configured ports. Document the published HTTP port in `.env.example`
  and set it with `APP_PORT`. Use the supported Vite Plus development setup;
  do not add broad CORS access to work around development routing.

## Growth rules

Start with files. Split responsibilities that change independently or need
unrelated dependencies. Keep related operations together when they share the
same domain rules and dependencies. Keep each workflow's steps together.
For example, separate connection management, publication preparation, and
analytics when their rules or dependencies change independently. Share their
existing SDK setup; do not copy it. Do not split only to reduce line count or
create a file for each CRUD operation or helper. Keep domain ownership and
import boundaries unchanged.

```text
Small:  src/http/handlers/documents.rs and src/models/document.rs
Larger: extract related document workflows into src/actions/ by responsibility
only when their dependencies or rules need independent ownership.
```

- Keep reads and writes for the same business responsibility together. Do not
  split modules only by database action.
- Keep page data loading in Laravel handlers. Extract reusable UI and
  layouts into their Laravel Inertia folders. Do not move a large component
  into an equally broad hook or create a folder for each operation.
- Follow domain boundaries for Laravel actions and services. Each workflow
  depends only on the models and services it uses. Do not collect domain APIs under
  `CoreDb`, `AppService`, or another application-wide service, even as named
  groups. Share database connections and runtime setup, not business APIs.
  Do not add forwarding-only services.
- When splitting a file, update callers, package exports, and schema
  registration in the owning Laravel application. Use concrete module
  paths. Do not keep a re-export-only barrel at the old path.
- Extract a shared package only for clear ownership, runtime isolation, or
  actual reuse. Do not create packages to match every domain folder.
- Add auth, cache, queue, storage, AI, and job modules only when required.
  Existing packages stay in place; do not remove them as part of an unrelated
  task.

## Architecture boundaries

```text
Simple CRUD:       Laravel route → handler → model → database
Business workflow: Laravel route → handler → domain action → models/services
Page response:     Laravel handler → Inertia props → React page
```

### Browser and data boundaries

- Keep server implementation and credentials out of browser code. Send only
  the props the page needs through explicit Rust responses. Keep SSR state
  request-local. External clients use documented JSON endpoints when needed.
- Validate inputs and mutation values at the Laravel boundary. Enforce domain
  invariants before writes and map internal failures to safe responses.
  Validate external data and conversions; database types do not prove validity.

### Handlers and domain workflows

- Use resource actions `index`, `show`, `create`, `store`, `edit`, `update`,
  and `destroy`. Use a focused sub-resource handler for other operations.
- Keep handlers thin: read typed input, check policies, call a model for a
  simple operation or call a focused `src/actions/` workflow, then return a
  page, redirect, or JSON. Do not add forwarding-only repositories or services.
- Use transactions for atomic work. Reuse domain rules from jobs, scripts,
  and HTTP handlers. Cross-domain calls use the owning action or service,
  not its handlers. Keep dependencies directional and acyclic.

### Integration ownership

- Keep configured clients and adapters in Laravel `src/services/` as needed.
  Keep storage keys, job workflows, and business decisions with their domain.
  Adapters must not import their callers. Register resources in `src/app.rs`.

### Import enforcement

- Enforce browser/server and cross-handler import boundaries with supported
  Vite Plus rules and Rust modules or crates. Cover aliases and relative paths.
  Verify accepted and rejected imports before claiming coverage. Use concrete
  paths, not re-export-only barrels.

## Rust application patterns

### Types and execution boundaries

- Use precise Rust types and `Result` for expected errors. Map external errors
  at integration boundaries without exposing internal details to clients.
  Use async APIs for I/O and keep blocking work off async executor threads.
- Use Laravel container bindings and request-scoped identity. Do not
  create a runtime or connection pool per request.

### Resources and concurrency

- Use Tokio task ownership and structured shutdown. Bound concurrency against
  database, Redis, storage, and upstream limits. Use bounded retries and
  backoff only for transient failures; make retried writes idempotent.
- For streams, verify backpressure, cancellation, disconnects, and limits.
  Process-local tasks and caches do not replace durable jobs or shared storage.

### Observability and library scope

- Use `tracing` with configured structured sinks and redact private data.
  Create or accept a request ID at every public boundary, return it in a
  response header, and propagate it through jobs and outbound requests. Use
  W3C `traceparent` when tracing is enabled.
- Trace HTTP handlers, domain services, database and cache calls, and workers.
  Configure sampling; retain error and slow-request sampling at least as high
  as normal traffic. Record endpoint rate, errors, and duration; queue depth,
  age, failures and retries; pool saturation, cache hit rate, CPU, and memory.
  Keep labels bounded and exclude user IDs, emails, and raw URLs.
- Include timestamp, level, service, environment, release, request or job ID,
  route, duration, and outcome in structured logs. Log errors once at the
  handling boundary with safe context. Never log bodies, credentials, cookies,
  authorization headers, payment data, or personal data.
- Add `/health` for liveness and `/ready` for readiness when used by the
  platform. Alert on sustained 5xx, p95 latency, backlog, repeated job failures,
  database saturation, and auth failures. Give alerts owners and runbooks; set
  retention from cost and privacy needs. Capture browser errors and Web Vitals
  only through the approved analytics path.

## HTTP, Inertia, and OpenAPI

### Contracts and authorization

- Use Laravel `Valid<T>` for bodies and `Query<T>` for filters. Put the body
  extractor last. Declare who can submit every validated input. Use explicit
  fill structs for model writes and distinguish absent fields from fields to
  clear. Authorize protected operations, including jobs and scripts.
- Use explicit page props for Inertia. Use ordinary paths, methods, statuses,
  and bodies for JSON APIs; do not add RPC envelopes.

### Server assembly and request lifetime

- Configure Laravel in `src/app.rs`. Register web routes and Inertia middleware
  in the web group. Share process-wide resource handles, not per-request pools.
  Bound request work. Respect cancellation and graceful shutdown where supported.

### Routing and public boundaries

- Keep JSON API, auth, webhook, and health routes distinct from Inertia pages.
  Unknown JSON API routes must not return frontend HTML. Keep cookies and
  page visits same-origin. Allow cross-origin APIs only for a named need.
  Return documented public errors without internal details.

### OpenAPI support for JSON APIs

- Add an OpenAPI contract only for a JSON API that needs it. Document real
  paths, parameters, bodies, responses, errors, and security. Use a tool that
  supports the pinned Laravel setup; do not add an Axum router to export it.
- If the project publishes a spec, preserve its URL or use `/openapi.json` and
  enforce access policy. Keep internal-only schemas and secrets out of public
  docs. Generate frontend types with `openapi-typescript` and use
  `openapi-fetch` for typed clients when useful. Do not generate clients for
  Inertia page visits.
- Keep a deterministic offline spec export when adopted. Check spec and type
  drift in CI. Do not hand-edit generated definitions. Validate network data
  at runtime when needed.

## Environment and validation

### Configuration and secrets

- Read and validate Rust server configuration in one server-only module before
  use. Pass validated connection settings and credentials explicitly to
  integrations. Do not scatter environment reads through services.
- Put only approved public values in browser configuration under
  `resources/js/lib/`. Treat `import.meta.env` values used by the client as
  public. Keep credentials out of client exports, logs, errors, responses,
  and build output.
- Give CI jobs that execute the app valid isolated configuration. Static
  tooling and OpenAPI export must not start the app or connect to services.
  Keep `.env` and secret files untracked.

### Local services and session security

- Use local PostgreSQL and, when needed, Redis through Docker Compose. Podman may
  run equivalent containers when Docker is unavailable. Use isolated storage
  resources for development. Do not use production data in local tests.
- Preserve existing session names and expiry contracts. Set `httpOnly` and
  secure production cookie settings. Prefer host-only cookies with
  `sameSite: lax`; use `none` only when required, with `secure` enabled.
  Protect state-changing requests from CSRF.
- For OAuth/OIDC, verify state, PKCE, callback targets, issuer, signatures,
  audience, expiry, and identity schemas. Validation is not authentication.

## Security hardening

- Set security headers at the public origin. Use HTTPS only in production and
  HSTS with `includeSubDomains` after verification. Set
  `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: strict-origin-when-cross-origin`, and a
  `Permissions-Policy` that denies unused capabilities. Set
  `frame-ancestors 'none'` unless embedding is required.
- Use a Content Security Policy with nonces or hashes. Do not allow
  `unsafe-eval`. Allow `unsafe-inline` only for a verified framework
  requirement. Allow only required origins for scripts, connections, images,
  frames, and workers. Allow approved analytics or payment origins only where needed, and permit
  the PWA service worker with `worker-src 'self'`.
- Rate limit public endpoints at the edge and in the application. Apply
  stricter limits to sign-in, token, password, upload, checkout, and webhook
  paths. Limit by IP and by authenticated user or tenant. Return `429` with
  `Retry-After`. Do not rely on client-side limits.
- Verify webhook signatures, timestamps, and replay windows before processing.
  Make handlers idempotent. Queue slow work and acknowledge within the provider
  timeout. Keep webhook routes public but rate limited and outside session
  authentication.
- Validate every outbound URL against an allowlist. Block loopback, link-local,
  private, and metadata addresses for user-supplied URLs. Use HTTPS and limit
  redirects. Do not fetch arbitrary URLs from server code.
- In multi-tenant apps, scope every tenant-owned query and mutation by tenant ID at the service
  boundary. Deny by default. Do not trust tenant IDs from the client. Add
  authorization tests for cross-tenant reads and writes.
- Keep CORS closed by default. Allow only known origins, methods, and headers.
  Do not combine wildcard origins with credentials.
- Commit the lockfiles. Run supported audits in CI. Review new dependencies,
  install scripts, and licenses. Do not add a package to solve a problem that
  platform APIs cover.
- Rotate secrets on a schedule and after exposure. Use separate values for
  development, preview, and production. Store them in the platform secret
  store. Never send secrets to the client, logs, analytics, or error reports.
- Return safe error messages to clients. Log details with a correlation ID
  server-side. Do not expose stack traces, SQL, provider responses, or
  configuration values.

## Authentication and authorization

### Mode and issuer

`AUTH_MODE` is application configuration, not a Laravel setting. Implement
and test both modes. Self-hosting defaults to no authentication when the
setting is absent. Set `AUTH_MODE=true` for deployments that require sign-in.
Do not expose private data on an untrusted network with authentication off.

| `AUTH_MODE` in `.env` | Behavior                                                                                                                                   |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| `true`                | Use custom authentication through the shared [Yopem Accounts](https://accounts.yopem.com) instance. Enforce app authorization server-side. |
| `off` or unset        | Default for self-hosting. Allow use without sign-in.                                                                                       |

Use the shared instance's OIDC setup. Do not use the starter's
session guard or built-in login, registration, or password flows. The app
owns the OIDC callbacks and local session. See the [Yopem Accounts integration
examples](https://github.com/yopem/accounts/tree/main/integrations).

### Authorization and token lifecycle

- Use app middleware to resolve the verified Yopem Accounts identity and
  enforce access to protected routes. Use Laravel session and policy tools
  where they fit the custom integration. Check the provider metadata, client
  ID, callback allowlist, subject schema,
  signing algorithms, issuer, audience, expiry, nonce, and key rotation. Do not
  invent claims or settings. Report unverified integration requirements.
- Use authorization code with PKCE and one-time, expiring state bound to the
  initiating session. Check callback state before exchange. Allow only safe
  application-local return paths. Verify tokens before reading identity.
- Keep tokens in server-managed sessions or secure HTTP-only app cookies,
  not browser storage. Persist refresh results when required. Clear app
  sessions on logout or invalid refresh credentials. Do not log codes,
  tokens, or verifiers. Preserve CSRF protection.
- When authentication is off, do not require a user or redirect to sign-in.
  Keep request validation, CSRF where applicable, rate limits, and webhook
  verification active. Treat this mode as trusted self-hosted access; warn
  operators not to expose private data on an untrusted network.

## Inertia and application patterns

### Routes and navigation

- Define URLs in Laravel `src/routes/web.rs` and compose pages in
  `resources/js/pages/`. Use kebab-case for all file and directory names
  under `resources/js/`. React component names can stay in PascalCase.
- Match Inertia page names to the exact file path without the extension:
  `posts/edit-details` resolves to `resources/js/pages/posts/edit-details.tsx`.
  When renaming starter pages, update `inertia::render` names, imports, and
  `HandleInertiaRequests::error_page()` to match. Verify welcome and error
  pages in both client and SSR builds.
- Use Inertia `Link` and navigation for internal visits and normal anchors
  for external links. Use the project's Laravel route URL helpers where
  supported. Use Laravel redirects after mutations.
- Keep filters, sort order, pagination, and selected tabs in URL query
  parameters. Validate them on the server. Keep temporary state, such as open
  dialogs, in components. Verify direct links and history after route changes.
- Keep layouts in `resources/js/layouts/`. Preserve access checks, nested
  layouts, and route behavior when moving pages. Enforce access through app
  middleware and server-side policies, not client navigation guards.
- Provide pending, empty, error, and not-found feedback. Return real missing
  or denied statuses through the supported Laravel Inertia error flow.

### Page composition and rendering

- Server-render every public page on a direct visit. Render pages that
  require sign-in on the client only. Both use Laravel routes and Inertia
  navigation. Keep the rendering rule tied to the route, not to whether
  the visitor happens to be signed in.
- Check the installed adapter for a supported way to select SSR by route
  or page. Do not assume `INERTIA_SSR=true` does this. If the adapter has no
  selector, use a supported integration that limits SSR to public routes.
  Do not pass protected page props to the SSR renderer. Report the gap if
  the split cannot be implemented with the pinned version.
- On direct visits, verify that public page content is in the initial HTML,
  not just in serialized props. Verify that protected pages render in the
  browser and that public pages hydrate without a markup mismatch.
- Compose focused filters, lists, and forms directly in the page component.
  Put reusable UI in `resources/js/components/`. Do not add a wrapper that
  only forwards to a second page component.
- Use `HandleInertiaRequests` for root view, asset versioning, and minimal
  shared props. Type props to match Rust. Use deferred props only when useful,
  with a loading state. Keep private fields and secrets out of page props.
- Prefer named exports. If the pinned Inertia resolver requires a default
  page export, follow its documented entry contract only at that boundary.
  Do not default-export reusable React components or hooks.

### Data and forms

- Load page data through Laravel handlers and Inertia props. Use partial
  reloads when they avoid unnecessary work. Do not add a separate query cache
  or JSON endpoint for data already owned by the page.
- Prefer Inertia `<Form>`; use Inertia `useForm` when programmatic control
  is needed. Keep Laravel validation authoritative. Show field errors, preserve
  form state on failure, make processing visible, and prevent duplicate
  submissions. If client validation is needed, prefer blur and submit over
  mount or every keystroke. Use Laravel redirects and flash after writes.
- Use TanStack Table only for interactive tables that need it and TanStack
  Virtual only for measured rendering problems. Preserve keyboard access.

### Server integration and optional features

- Keep AI provider setup and execution on the Laravel server. Validate tool
  inputs and structured output at the server boundary.
- Use `lucide-react` icons with the `Icon` suffix in import names.

## Yopem UI and StyleX

### Source installation and styling

- Read https://ui.yopem.com/docs/installation and component docs before use.
  Run the compatible `@yopem-ui/cli` in the repository root. Keep `ui.json` there.
  Set `@/*` to `./resources/js/*` and install copied primitives under
  `resources/js/components/ui/`. Import local source, not a runtime UI package.
- Use Yopem UI before custom controls or raw Base UI primitives. Retain their
  semantic elements, accessibility, event handlers, and refs. Keep UI in the
  owning app; do not create a shared UI package.
- Use `stylex.create`, semantic tokens, `xstyle`, and `stylex.props(...)`.
  Prefer component variants and sizes before overrides. Change shared tokens
  for app-wide styles. Preserve contrast and focus, hover, and disabled states.
  Do not add Tailwind for Yopem UI styles.
- Use the [Yopem UI design system](https://ui.yopem.com/llms.txt). Use
  [Polar](https://polar.sh) as a visual reference; do not name this design
  reference in application code or commit history.

### Theme and tooling integration

- A fixed theme needs no provider. For theme switching, run the theme script
  before hydration with matching SSR and client defaults. Pass the CSP nonce
  when required.
- Preserve the CLI's StyleX build integration, source aliases, root styles,
  and lint rules. Merge lint and format settings into `vite.config.ts`.
  Keep plugin recommended rules, `no-raw-stylex-colors`, and documented
  overrides for copied primitives and the root document. Match overrides to
  `resources/js/components/ui/**` relative to the owning app.
- For UI setup or token changes, run a production build locally. Check CSS
  output and hydration in the browser.

### Brand assets

Use the private [`yopem/resources`](https://github.com/yopem/resources) repository as the source for brand assets. Access it with the authenticated GitHub CLI (`gh`). Do not assume it is public.

- **Logo:** Adapt `components/brand-logo.tsx` and `components/brand-logo-path.ts` to the app's frontend stack. Keep the original mark. Do not redraw it or add a dependency for it.
- **Icons and manifest:** Copy these files from `icons/` to the app's public assets:
  - `apple-touch-icon.png`
  - `favicon-96x96.png`
  - `favicon.ico`
  - `favicon.svg`
  - `site.webmanifest`
  - `web-app-manifest-192x192.png`
  - `web-app-manifest-512x512.png`
- **Open Graph image:** Use `og.png`.
- Point the favicon, manifest, and social metadata to the copied asset paths.

## Accessibility

- Meet WCAG 2.2 AA for every web screen. Treat accessibility as a release
  requirement. Check it during implementation.
- Prefer semantic HTML and the accessible Yopem UI and Base UI primitives.
  Keep native roles and keyboard behavior. Do not replace a button, link, or
  input with a clickable `div`.
- Give every control a programmatic label. Connect help text and errors with
  `aria-describedby`, set `aria-invalid`, and move focus to the first invalid
  field on submit. Use a live region for asynchronous status and errors.
- Support full keyboard operation. Provide a visible focus indicator, a skip
  link, logical focus order, and focus return after dialogs and menus. Never
  trap focus outside a modal.
- Manage focus on route changes and announce the new page title. Keep one `h1`
  per page and do not skip heading levels.
- Meet contrast requirements: 4.5:1 for normal text and 3:1 for large text and
  interactive boundaries. Do not use color alone to convey state.
- Respect `prefers-reduced-motion`. Avoid autoplay, flashing, and motion that
  cannot be paused. Keep content usable at 200% zoom and 400% reflow, and at
  increased text spacing.
- Use touch targets of at least 24 by 24 CSS pixels, with 44 by 44 preferred.
  Keep controls usable with one pointer and with touch.
- Give images useful `alt` text and mark decorative images empty. Hide
  decorative icons from assistive technology and give icon-only buttons an
  accessible name.
- Use table captions and header scopes. Announce sort changes with `aria-sort`.
  Do not use tables for layout.
- Test with a keyboard only, at high zoom, and with a screen reader before
  release. Add automated checks only as a supplement, not as the only test.

## PWA, SEO, and analytics

### PWA and offline

- Every web app is a PWA. Ship a web manifest, a service worker, install
  icons, and an offline fallback. Use `vite-plugin-pwa` with the pinned Vite
  Plus and Laravel Inertia setup. Use one manifest at `/site.webmanifest`.
  Do not let the plugin generate a second manifest.
- Keep `site.webmanifest` and icons in `public/`. Provide 192 and 512 pixel
  icons, a maskable icon, `start_url`, `scope`, `display: standalone`, theme
  color, and background color. Do not put secrets in the manifest.
- Precache only build assets and public static files. Use a network-first
  policy for public document navigation and a clear offline fallback. Never
  cache requests with `X-Inertia`, `/api` or `/auth` responses, webhook or
  checkout responses, or authenticated HTML.
- Register the service worker in the browser only, after the app loads. Do not
  register it during SSR, build, or test. Prompt before activating a new
  version, and remove old caches on activation.
- Serve `sw.js` from the origin root with `Cache-Control: no-cache` and
  `Service-Worker-Allowed: /`. Set `worker-src 'self'` in the CSP. Do not load
  a service worker from another origin.
- Verify installability, offline fallback, update, and cache cleanup.
  Test with the network offline and with a slow connection.

### SEO and discoverability

- Render public content on the server. Do not depend on client JavaScript for
  titles, descriptions, or primary content.
- Set a unique title, meta description, canonical URL, and Open Graph and
  Twitter metadata for every public route. Use Inertia `Head` and the Laravel
  root view to expose metadata in SSR.
- Generate `sitemap.xml` from public routes and serve `robots.txt`. Exclude
  authenticated, preview, checkout, and duplicate URLs. Use `noindex` on
  private and staging pages.
- Add structured data only for real entities, such as Organization, WebSite,
  Product, and BreadcrumbList. Keep it consistent with visible content.
- Use one canonical host and one trailing-slash policy. Redirect permanent
  moves with `301`. Return `404` for missing pages and `410` for removed
  content.
- Keep URLs stable and human-readable. Do not put session IDs or personal data
  in URLs.
- Do not index the PWA offline page.

### Analytics

- Use Google Analytics 4 and Umami through one analytics module in the web
  app. Do not call `gtag` or `umami` from components.
- Configure both providers through `.env` and the public client config:
  `PUBLIC_ANALYTICS_ENABLED`, `PUBLIC_GA_MEASUREMENT_ID`,
  `PUBLIC_UMAMI_SCRIPT_URL`, and `PUBLIC_UMAMI_WEBSITE_ID`. Configure Vite's
  `envPrefix` as `PUBLIC_`. Expose only public values with this prefix. These
  IDs are public, not secrets.
- Load a provider only when its ID is present and analytics is enabled. Do not
  fail the app when a value is absent. Disable analytics in tests and local
  development unless explicitly enabled.
- Set Google Analytics Consent Mode defaults to denied before loading the tag.
  Load Google Analytics only after consent where law or policy requires it,
  then update consent from the choice. Umami is cookieless by default, but
  disclose it in the privacy policy.
- Track a small, documented event taxonomy. Use stable names and a typed
  `trackEvent` helper. Track page views from one Inertia navigation subscription, not from every
  component.
- Never send names, emails, user IDs, tokens, payment data, free-text input, or
  URLs with query strings. Use opaque IDs only when necessary.
- Allow approved analytics origins in the CSP. Do not cache analytics
  scripts in the service worker. Keep analytics for web only unless the
  project explicitly requests another target.

## Payments

Add payments only when requested. Use the approved provider and verify its
contract before implementation.

- Keep provider access server-only. Load the access token, webhook secret,
  product IDs, and sandbox or production environment through validated config. Never
  expose the access token or webhook secret to the client.
- Create checkout sessions on the server from a configured product ID and the
  authenticated customer. Redirect to the provider's hosted checkout. Do not collect
  card data or embed payment fields.
- Verify webhook signatures and timestamps before parsing. Reject invalid
  requests with `403`. Deduplicate by webhook event ID and make handlers
  idempotent. Acknowledge quickly and queue slow fulfillment.
- Store provider customer, subscription, order, and event IDs. Derive
  entitlements from subscription status in the database. Check entitlements at
  the service boundary; do not trust client flags.
- Handle activation, renewal, cancellation, past-due, refund, and revocation
  events. Keep a reconciliation job or endpoint for missed webhooks.
- Use the provider's customer portal for payment method and subscription changes.
  Do not build card management.
- Use sandbox mode for development and tests. Never use production keys in
  local or preview environments.
- Use a verified Rust SDK or documented provider HTTP API and a compatible
  signature verifier. Check their pinned versions and webhook format first.

## Rust data, storage, and background work

### Models, PostgreSQL, and migrations

- Use Laravel models and typed queries. Use parameterized SQL for direct
  queries when needed; never concatenate untrusted SQL. Use Laravel's bounded
  process-wide pool and supported transaction APIs. Verify rollback and
  propagation; sharing a pool does not make operations atomic.
- Keep `[lib] name = "app"` unless an existing workspace requires a different
  name. Declare modules in `src/lib.rs` and their owning `mod.rs` files.
  Eager load needed relationships and paginate with a stable order.
- Give every CRUD resource a `status` field. Support `active`, `draft`, and
  `in_trash` plus domain-specific states. Support a reversible trash action
  and a separate, explicitly authorized permanent deletion action.
- Use bounded timeouts and verify cancellation. Do not retry uncertain writes
  without idempotency. Apply reviewed forward-only migrations from
  `database/migrations/` through Laravel's supported migration command. Use
  the migration registration in `src/app.rs` and keep `build.rs` up to date.
  Never change a migration already run in a shared environment. Back up and
  confirm the target before destructive work. Do not use schema push
  or manual database edits in place of reviewed migrations.

### Redis

- Use the installed Laravel Redis driver where supported. Verify connection
  management and atomic primitives against the pinned versions.
- Keep key names, serialization, TTLs, invalidation, and error mapping in
  owning cache services. Validate decoded values. Separate users, workspaces,
  environments, and schema versions in keys. Never expose private values in
  public caches. Specify outage and miss behavior; authorization fails closed.
- Use atomic operations for coordination. In-process caches do not coordinate
  multiple processes.

### Objects through S3-compatible storage

- Use Laravel storage with the supported S3-compatible driver for Cloudflare
  R2. Verify endpoint and credential settings. Keep credentials server-only.
- Put reusable storage access in Laravel services and domain keys and
  workflows in the owning Laravel action or job. Validate size, type, magic
  bytes, ownership, and download permissions. Use bounded streams with
  backpressure and cancellation.
- Presigned URLs are bearer access: authorize first, use short expiry, restrict
  operations and keys, and never log URLs. Model partial failure, cleanup, and
  idempotency across PostgreSQL, Redis, and object storage.

### Background work, mail, and media

- Use Laravel jobs, workflows, listeners, or the scheduler as appropriate.
  In-memory tasks do not survive process failure. Use bounded concurrency and
  graceful shutdown. Verify the selected driver's durability and connection
  lifecycle; do not assume Redis or another queue protocol is interchangeable.
  Keep workflow side effects in replay-safe steps. Keep schedule callbacks
  in `src/console/mod.rs` thin; dispatch a job or call an action.
- Keep producers, workers, queue names, and payloads in the owning domain.
  Validate payloads on dequeue. Pass IDs and small values, not secrets or
  large objects. Make jobs idempotent, bound retries and backoff, retain
  failure evidence, and acknowledge only after required writes succeed.
- Run workers and scheduled tasks through supported Laravel entrypoints.
  Do not start them during SSR, build, or static checks.
- Use Laravel mail with Cloudflare Email Sending over SMTP when needed.
  Verify supported settings in the installed framework docs.
- Use the Rust `image` crate for requested image processing. Bound input bytes,
  dimensions, concurrency, and output size. Verify format support.

## Code conventions

### Rust file names

- Use `snake_case` for `.rs` file names and Rust module directory names.
  Use `user_profile.rs`, not `user-profile.rs`. Cargo package names can
  still use `kebab-case`.

### Types, declarations, and imports

- Keep type safety. Do not use `any`, `as any`, or `as unknown as`. Use accurate
  types, generics, narrowing, and schema decoding instead of unsafe assertions.
- Use `const` when TypeScript reassignment is unnecessary. Use Rust `tracing`
  for server logs. Do not use `console.log`; use appropriate console levels
  in frontend tooling only when needed.
- React components and hooks use named `export function` declarations. See
  the Inertia page entry exception above.
- Prefer function declarations for named functions. Let shared lint rules govern
  anonymous callbacks.
- Prefer inferred return types unless a public contract needs an explicit type.
- Use static imports. Do not use `await import()`.
- Omit file extensions where the bundler supports this. Use valid Node.js ESM
  imports for scripts that run without a bundler.

### Clarity and check failures

- Add comments only for behavior that clear names and structure cannot explain,
  or for a required lint safety justification.
- Apply the Readability contract to components and functions. Keep each
  responsible for one coherent task.
- Fix check failures at their source. Refactor the code and try a solution
  that satisfies the rule before considering a suppression. Do not weaken
  types, remove assertions, or change rule settings to hide failures.

### IDs and random strings

- In TypeScript, use [nanoid](https://github.com/ai/nanoid) to generate
  IDs and strings of random characters.
- In Rust, use [nid](https://docs.rs/nid/latest/nid/) to generate IDs and
  strings of random characters.
- Use `nid` string IDs for new application-owned database records created
  by Laravel, including starter models you adopt in a new app. Set matching
  types on primary and foreign keys before the first shared migration. Do
  not use auto-incrementing numeric IDs for new application models.
- Do not rewrite shipped migrations or replace existing keys in place.
  Migrate legacy keys only through an explicit compatibility plan. Do not
  replace provider subject IDs or keys required by framework-managed tables.

## Build and deployment

### Build artifacts and server integration

- Build Laravel with Cargo using the pinned toolchain and lockfile. Run
  `vp run build:ssr` to build the Inertia client and SSR assets. Package the
  executable and the required runtime files. Verify asset paths against the
  pinned framework before copying artifacts.
- The starter disables SSR by default. Set `INERTIA_SSR=true` and run
  `vp run ssr` alongside Laravel. The starter runs
  `node bootstrap/ssr/app.js`. Keep the SSR service private. Confirm the
  public SSR and protected SPA split in the deployed configuration.
- Use one `Dockerfile` and one `docker-compose.yml` for development and
  production. Set the published port with `APP_PORT` in `.env`; document
  the default in `.env.example`. Keep SSR, database, and workers private.

### Runtime and release safety

- Pin tested Rust build and compatible runtime images plus the package
  manager and supported SSR runtime. Do not use floating `latest` tags.
  Use `vp install --frozen-lockfile` and Cargo locked mode for release builds.
- On termination, drain requests within a limit and stop owned tasks.
  Verify signal delivery in a local or test environment. Run migrations only as an
  approved release step. Rollback does not undo database or storage writes.
  Keep backups and recovery steps. Isolate environments and secrets.
- Do not add deployment infrastructure unless requested.

## Git hooks

- Install a compatible Lefthook version and keep its configuration in the root
  `lefthook.yml`. Use Lefthook as the Git hook manager. Preserve existing hook
  behavior when migrating it.
- On `pre-commit`, lint and check formatting for every applicable staged file.
  Use the staged snapshot, not unstaged edits. Typecheck the full owning
  projects and affected dependents so the staged changes are covered with
  their real project configuration. Do not pass individual files to a
  project-based typechecker as a substitute for project checking.
- On `pre-push` to `origin`, run lint, format checks, and typechecks for the
  full repository at each distinct pushed ref tip. Check the actual pushed
  commits, not just the current working tree. Detect `origin` from the Git
  hook's remote name or matching URL. Handle new branches, multiple refs, and
  tags that point to commits; a deletion-only push has no snapshot to check.
  Report unsupported refs instead of claiming that they passed.
- Run checks against isolated snapshots or an equivalent safe method. Preserve
  the index, unstaged and partially staged edits, untracked files, and pushed
  commits. Use formatter check mode; do not rewrite files during a push. If a
  commit hook applies fixes, protect partially staged changes and stage only
  intended fixes. Do not silently add unrelated changes.
- Route each file to the applicable tools. Handle added, changed, renamed, and
  deleted paths; never pass deleted paths as existing files. Report unsupported
  files that require checks and unavailable tool capabilities instead of
  claiming coverage. A failed check blocks the commit or push. Keep full CI
  checks enabled.
- Run lint, format, and typecheck locally by default as well as in hooks.
  Use the focused tests in Validation workflow for behavior changes.
- Use Vite Plus and the frontend typecheck script, plus rustfmt, Clippy, and
  Cargo checks for Rust. Cover all owning projects and affected dependents.

## Validation workflow

### Laravel tests

- Load `testing-laravel-rust-apps`. Read `testing.md` and the applicable
  subsystem guides bundled with the installed `laravel-rust` version.
- Define the expected behavior and focused tests before changing application
  behavior. Put HTTP feature tests in `tests/`, grouped by resource. Use
  `#[laravel::test]` to send requests through the app and check the response,
  database changes, and dispatched work. Test app behavior, not Laravel itself.
- Use an isolated test database, `refresh_database()`, and model factories.
  Use Laravel subsystem fakes for external effects. Do not mock database
  queries. Test jobs, listeners, and scheduled work directly; do not invoke
  the scheduler to test a job.
- For changed endpoints, cover the cases that apply: guest access, denied or
  cross-tenant access, invalid input, and a valid request. For an Inertia form,
  check the redirect, field errors, and saved data as applicable.

### React Doctor

- Add `react-doctor` as an app development dependency.
  From the repository root, run `pnpm exec react-doctor . --scope full --verbose`.
  Run this check in CI and after changes to `resources/js/` or its tooling.
- Include all supported source files in `resources/js/`. Do not use a
  changed-files scan in place of the full scan. Require a project score
  of `100/100` and no findings in `resources/js/`.
- Fix the cause of each finding and rerun the full scan. Do not exclude
  files or disable rules to reach 100. If the scan fails or skips source
  files, report the check as incomplete.

### Run checks

- After implementation, run lint, format, typecheck, and the affected tests.
  Select test files or cases by name. Do not run the full project suite.
- Check browser behavior locally when it cannot be verified by an HTTP test,
  such as hydration, keyboard use, or offline behavior. Save evidence for
  those checks outside tracked files. Ask for approval before deployment,
  production access, or destructive operations.
- Fix the cause of failures and rerun the affected checks. Do not disable
  checks or tests to make them pass. Report results and any checks not run.

## Generated, runtime, and protected files

- Do not manually edit generated asset manifests, framework caches, or
  migration metadata. Use their owning tools.
- Ignore build output and local runtime state. Commit reviewed Laravel
  migrations and required migration files.
- Keep Rust server integrations, credentials, and services out of browser
  bundles. Generated frontend API types and client modules must be browser-safe.
- Do not hand-edit generated OpenAPI types. Follow the project's documented
  policy for committing or ignoring generated specifications and types.
- Do not commit secrets, local environment files, credentials, sensitive logs,
  build output, dependency caches, or temporary files.

## Git and completion

- Keep one commit per feature, fix, or context switch.
- Check `git status` before and after work.
- Do not include unrelated files in a commit.
- Before completion, check that each new file belongs to its owning domain
  or shared module. Check that cross-domain dependencies remain acyclic
  and handlers, jobs, and commands do not copy business logic.
- Follow the Validation workflow above. Report changed files, tests and
  checks run, and any checks not run with the reason. Report unresolved
  boundary violations and tooling gaps.
- Use one Conventional Commit. Follow the repository title and body limits,
  and use Simplified Technical English in new instructions and comments.

## Framework skills

Use the upstream skill names below in `.agents/skills/`. In a global skill
installation, the short names may have a `laravel-rust-` prefix. Read the
installed crate's Markdown docs through `writing-laravel-rust-apps` before
selecting framework APIs. Apply project-specific Inertia and Yopem UI rules
where the generic starter examples differ.

| Skill                       | Required practice when the task applies                                                                                                                                                                                                                                |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `writing-laravel-rust-apps` | Locate the installed crate docs with `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` using Node.js. Use resource handlers for HTTP work, focused sub-resources for other operations, and plain functions in `src/actions/` for shared workflows.      |
| `database-and-models`       | Keep each model, its policy, and its factory together. Use typed columns and explicit eager loading. Add a forward migration instead of editing one that already ran in a shared environment.                                                                          |
| `validation-and-input`      | Use Laravel `Valid<T>` for bodies and `Query<T>` for query strings. Put the body extractor last; use `ValidRequest<T>` if the handler also needs the request. Declare who can submit the input. Use `Sometimes<T>` for PATCH fields that can be omitted.               |
| `auth-and-authorization`    | When auth is enabled, use the app’s Yopem Accounts identity and route middleware. Check model access with policies. Treat sign-in and input validation as separate from permission checks.                                                                             |
| `ai-sdk`                    | When a feature needs AI, use the Laravel AI SDK on the server. Validate tool inputs and structured output.                                                                                                                                                                |
| `queues-and-workflows`      | Use jobs for durable background work and workflows for durable multi-step work. Declare the Rust modules and add framework migrations for database-backed queues or workflows. Put workflow side effects in replay-safe steps. Keep scheduled callbacks thin.          |
| `inertia-frontend`          | Resolve page names under `resources/js/pages/`. Use `HandleInertiaRequests` for shared props and Inertia `<Form>` or `useForm` for submissions. Return Laravel redirects and validation errors; do not add a parallel client validation schema.                        |
| `testing-laravel-rust-apps` | Use resource-based HTTP feature tests with the test database, model factories, and subsystem fakes. Check response and saved state. Test jobs, listeners, and scheduled actions directly. Run only affected test files or cases.                                       |
| `upgrading-laravel-rust`    | Record the resolved version with `cargo pkgid laravel-rust`. Keep existing features and local patches. After the update, read the new version’s `docs/upgrade.md` and apply relevant steps in version order. Run the affected checks and inspect `route:list` locally. |

## Sources

- Laravel for Rust: https://docs.rs/laravel-rust/ and the installed crate docs.
- Official Laravel Rust 0.x skills: https://github.com/laravel/rust/tree/0.x/.agents/skills.
- Inertia v3: https://inertiajs.com/docs/v3 (use the crate docs for Rust APIs).
- Vite Plus: https://viteplus.dev/.
- Import a legacy lockfile: https://pnpm.io/cli/import.
- Rust and Cargo: https://doc.rust-lang.org/cargo/.
- Google Rust Style Guide: https://google.github.io/styleguide/rustguide.html.
- Yopem UI: https://ui.yopem.com/docs/installation.
- Yopem Accounts: https://github.com/yopem/accounts/tree/main/integrations.
- OpenAPI TypeScript and openapi-fetch: https://openapi-ts.dev/.
- PWA: https://vite-pwa-org.netlify.app/.
- WCAG 2.2: https://www.w3.org/TR/WCAG22/.
- Google Analytics 4: https://developers.google.com/analytics/devguides/collection/ga4.
- Umami: https://umami.is/docs.
