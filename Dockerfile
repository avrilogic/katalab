# syntax=docker/dockerfile:1

# One image: one binary that serves the API and the web app. Generated code is
# checked in, so the build needs neither buf nor protoc.
#
#   docker build -t katalab .
#   docker run --rm -p 8820:8820 -e KATALAB_DATABASE_URL=… katalab

# --- Web app: static SvelteKit build -----------------------------------------
FROM --platform=$BUILDPLATFORM node:26-alpine AS webui
WORKDIR /src/webui
COPY webui/package.json webui/package-lock.json webui/.npmrc ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY webui/ ./
RUN npm run build

# --- Backend: Rust binary with the web app embedded --------------------------
FROM rust:1.100-trixie AS build-rust
WORKDIR /src/backend
COPY backend/ ./
COPY --from=webui /src/webui/build/ ./crates/server/dist/
ARG VERSION=dev
# The caches keep crates and compiled dependencies between builds. target/ is
# a cache mount and not part of the layer, so the binary is copied out. The mount
# has a name, or it would be shared with other projects that build in the same
# folder. cargo looks at the time of a file only: without `touch`, an older commit
# would get the program of a newer one.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=katalab-target,target=/src/backend/target,sharing=locked \
    find . -path ./target -prune -o -type f -exec touch {} + && \
    VERSION=$VERSION cargo build --release --locked -p katalab-server && cp target/release/katalab /katalab

# --- Runtime -----------------------------------------------------------------
FROM gcr.io/distroless/cc-debian13:nonroot AS rust
COPY --from=build-rust /katalab /katalab
COPY legal/ /legal/
USER nonroot:nonroot
EXPOSE 8820
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 CMD ["/katalab", "healthcheck"]
ENTRYPOINT ["/katalab"]
CMD ["serve"]
