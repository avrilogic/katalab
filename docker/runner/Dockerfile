# syntax=docker/dockerfile:1

# The runner service. Build it from the root of the repo:
#   docker build -t katalab-runner -f docker/runner/Dockerfile .
FROM rust:1.100-trixie AS build
WORKDIR /src/backend
COPY backend/ ./
ARG VERSION=dev
# As in the Dockerfile of the app, which shares the caches.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,id=katalab-target,target=/src/backend/target,sharing=locked \
    find . -path ./target -prune -o -type f -exec touch {} + && \
    VERSION=$VERSION cargo build --release --locked -p katalab-runner && cp target/release/katalab-runner /katalab-runner

FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /katalab-runner /katalab-runner
USER nonroot:nonroot
EXPOSE 8821
HEALTHCHECK --interval=5s --timeout=5s --start-period=60s --retries=3 CMD ["/katalab-runner", "healthcheck"]
ENTRYPOINT ["/katalab-runner"]
CMD ["serve"]
