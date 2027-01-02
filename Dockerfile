ARG NODE_VERSION=24.24.0
FROM docker.io/library/node:${NODE_VERSION}-bookworm-slim AS frontend
WORKDIR /app
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN corepack enable && pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
ARG PUBLIC_ANALYTICS_ENABLED
ARG PUBLIC_ANALYTICS_PRIVACY_URL
ARG PUBLIC_UMAMI_SCRIPT_URL
ARG PUBLIC_GA_MEASUREMENT_ID
ARG PUBLIC_UMAMI_WEBSITE_ID
RUN pnpm exec vp run build:ssr \
    && test -s public/build/manifest.json \
    && test -s bootstrap/ssr/app.js \
    && pnpm prune --prod

FROM docker.io/library/rust:1.100.1-bookworm AS rust-build
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database

FROM rust-build AS rust-local
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --locked --bin social && install -D target/debug/social /out/social

FROM rust-build AS rust-production
RUN --mount=type=cache,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,target=/app/target,sharing=locked \
    cargo build --locked --release --bin social && install -D target/release/social /out/social

FROM docker.io/library/node:${NODE_VERSION}-bookworm-slim AS runtime
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=frontend /app/package.json ./
COPY --from=frontend /app/node_modules ./node_modules
COPY --from=frontend /app/public ./public
COPY --from=frontend /app/bootstrap/ssr ./bootstrap/ssr
COPY resources/views ./resources/views
COPY docker-entrypoint.sh /usr/local/bin/social-entrypoint
RUN chmod 755 /usr/local/bin/social-entrypoint \
    && mkdir -p storage/app storage/logs \
    && chown -R node:node storage
USER node
EXPOSE 8000
ENTRYPOINT ["social-entrypoint"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8000"]

FROM runtime AS local
COPY --from=rust-local /out/social /usr/local/bin/social

FROM runtime AS production
COPY --from=rust-production /out/social /usr/local/bin/social
