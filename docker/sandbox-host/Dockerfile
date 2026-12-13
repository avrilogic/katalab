# syntax=docker/dockerfile:1

# The Docker daemon of the sandboxes, with gVisor as its runtime and the
# sandbox's root file system inside. It needs no network and no registry:
# what is in this image is all there is. See docu/runner.md.

# --- What a sandbox sees -------------------------------------------------------
FROM rust:1.100.1-slim AS sandbox
# rustup's proxies cost time in every call, so the toolchain itself goes onto
# the PATH (entrypoint.sh).
RUN rustup component add clippy \
    && ln -s "$(rustc --print sysroot)" /opt/rust \
    && rm -rf /opt/rust/share/doc /usr/share/doc /usr/share/man
# tokio, for the exercises about async: built once, all its parts in one
# folder where rustc finds them.
WORKDIR /build
COPY crates.toml Cargo.toml
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build -q \
    && mkdir /opt/crates \
    && find target/debug \( -name 'lib*.rlib' -o -name 'lib*.so' \) -exec cp {} /opt/crates/ \; \
    && cp "$(find target/debug -name 'libtokio-*.rlib' | head -1)" /opt/crates/libtokio.rlib \
    && rm -rf /build /usr/local/cargo/registry
WORKDIR /
COPY clings.h /opt/clings/include/clings.h
# Nobody, and no way to become somebody.
RUN find / -xdev -perm /6000 -type f -exec chmod a-s {} +

# --- gVisor --------------------------------------------------------------------
FROM alpine:3.23 AS gvisor
ARG GVISOR_VERSION=20261207.4
ARG GVISOR_SHA512=f28c69c5312596b0fcb828158cb95476b58178b0062372f0c0ac3081bb2597316d2341ff2659fcc2c01f89c4d9dfde2e667ca8624af903c25f79fcb8bd2c4bf8
RUN apk add --no-cache tar zstd
RUN set -eu; \
    url="https://storage.googleapis.com/gvisor/releases/release/${GVISOR_VERSION}/x86_64/gvisor.tar.zstd"; \
    wget -q -O /gvisor.tar.zstd "$url"; \
    echo "${GVISOR_SHA512}  /gvisor.tar.zstd" | sha512sum -c -; \
    mkdir /out && tar --zstd -xf /gvisor.tar.zstd -C /out

# --- Daemon --------------------------------------------------------------------
FROM docker:29-dind
COPY --from=gvisor /out/ /usr/local/bin/
COPY --from=sandbox / /sandbox/
COPY daemon.json /etc/docker/daemon.json
COPY entrypoint.sh /usr/local/bin/sandbox-host
# The runner's user (65532 in distroless) may use the socket.
RUN chmod +x /usr/local/bin/sandbox-host \
    && addgroup -g 65532 runner \
    && cat /proc/sys/kernel/random/uuid > /sandbox.version
HEALTHCHECK --interval=5s --timeout=5s --start-period=120s --retries=3 \
    CMD docker -H unix:///run/sandbox/docker.sock image inspect katalab-sandbox:current >/dev/null
ENTRYPOINT ["sandbox-host"]
