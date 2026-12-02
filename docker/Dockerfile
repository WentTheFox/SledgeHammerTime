# SledgeHammerTime (Laravel Rust): one build, one runtime image (target: app).
#   docker buildx bake -f docker/docker-bake.hcl            (see docker-bake.hcl; context is the repository root)
# Environment differences are runtime configuration only: APP_KEY, DATABASE_URL and the rest come from the
# environment. The one process is the server; the same image runs the other commands by passing arguments:
#   docker run IMAGE                    serves on 0.0.0.0:8000 (health check: GET /up)
#   docker run IMAGE migrate --force    applies the migrations (the schema is compiled into the binary)
#   docker run IMAGE queue:work         runs a queue worker
ARG NODE_IMAGE=node:24-trixie-slim
ARG RUST_IMAGE=rust:1.100-trixie
ARG RUNTIME_IMAGE=debian:trixie-slim
ARG PNPM_VERSION=12.9.1

# ---------------------------------------------------------------------------------------------------------
# The frontend output is architecture independent, so it is built once on the builder's own architecture.
FROM --platform=$BUILDPLATFORM ${NODE_IMAGE} AS frontend
ARG PNPM_VERSION
ENV CI=true
RUN npm install -g pnpm@${PNPM_VERSION}
WORKDIR /app
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile
COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY lang/config.json ./lang/config.json
COPY public ./public
ARG GIT_COMMIT_HASH
ARG GIT_COMMIT_DATE
ENV GIT_COMMIT_HASH=${GIT_COMMIT_HASH} \
    GIT_COMMIT_DATE=${GIT_COMMIT_DATE}
RUN pnpm run build

# ---------------------------------------------------------------------------------------------------------
FROM ${RUST_IMAGE} AS backend
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo

# Compile the dependencies against empty sources first, so that this layer is reused until Cargo.toml or Cargo.lock change
RUN mkdir -p src database/migrations database/seeders \
 && echo 'fn main() {}' > src/main.rs \
 && touch src/lib.rs database/seeders/mod.rs \
 && cargo build --release \
 && rm -rf src database

COPY src ./src
COPY database ./database
# Cargo decides what to rebuild by modification time, and the copied files may be older than the dummy build output
RUN touch src/main.rs src/lib.rs \
 && cargo build --release \
 && mkdir /out \
 && cp target/release/sledgehammertime-rust /out/app

# ---------------------------------------------------------------------------------------------------------
FROM ${RUNTIME_IMAGE} AS app
ARG GIT_COMMIT_HASH=unknown
ARG GIT_COMMIT_DATE=unknown
LABEL org.opencontainers.image.revision=${GIT_COMMIT_HASH} \
      org.opencontainers.image.created=${GIT_COMMIT_DATE} \
      org.opencontainers.image.source=https://github.com/WentTheFox/SledgeHammerTime
ENV GIT_COMMIT_HASH=${GIT_COMMIT_HASH} \
    APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home-dir /app --shell /usr/sbin/nologin app

# The application finds public/, resources/ and storage/ in the directory it starts from, so that is the working directory
WORKDIR /app
COPY --from=backend /out/app ./sledgehammertime
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY lang ./lang
RUN mkdir -p storage/app storage/logs && chown -R app:app storage
USER app
EXPOSE 8000
ENTRYPOINT ["/app/sledgehammertime"]
