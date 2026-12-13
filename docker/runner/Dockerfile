# syntax=docker/dockerfile:1

# The runner service. Build it from the root of the repo:
#   docker build -t katalab-runner -f docker/runner/Dockerfile .
FROM --platform=$BUILDPLATFORM golang:1.27-alpine AS build
ARG TARGETOS
ARG TARGETARCH
ARG VERSION=dev
ENV CGO_ENABLED=0 GOTOOLCHAIN=local GOWORK=off
WORKDIR /src/backend
COPY backend/go.mod backend/go.sum ./
RUN --mount=type=cache,target=/go/pkg/mod go mod download
COPY backend/ ./
RUN --mount=type=cache,target=/go/pkg/mod \
    --mount=type=cache,target=/root/.cache/go-build \
    GOOS=$TARGETOS GOARCH=$TARGETARCH \
    go build -trimpath -ldflags="-s -w -X main.version=$VERSION" -o /out/katalab-runner ./cmd/katalab-runner

FROM gcr.io/distroless/static-debian13:nonroot
COPY --from=build /out/katalab-runner /katalab-runner
USER nonroot:nonroot
EXPOSE 8821
HEALTHCHECK --interval=5s --timeout=5s --start-period=60s --retries=3 CMD ["/katalab-runner", "healthcheck"]
ENTRYPOINT ["/katalab-runner"]
CMD ["serve"]
