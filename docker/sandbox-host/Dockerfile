# syntax=docker/dockerfile:1

# The Docker daemon of the sandboxes, with gVisor as its runtime and the
# sandbox's root file system inside. It needs no network and no registry:
# what is in this image is all there is. See docu/runner.md.

# --- Go, for the sandbox (spec 009) ---------------------------------------------
FROM golang:1.27-bookworm AS go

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
# Python 3 with its standard library only, and g++ of the same suite as gcc
# (spec 009, story 6: about 60 MB, measured 2026-12-17).
RUN apt-get update && apt-get install -y --no-install-recommends python3 g++ \
    && rm -rf /var/lib/apt/lists/* /usr/share/doc /usr/share/man
# asmrun runs the programs of the assembly course under ptrace, to name the
# line of a crash (spec 011). binutils (as, ld, addr2line) come with gcc.
COPY asmrun.c /opt/katalab/asmrun.c
RUN gcc -O2 -Wall -Wextra -Werror -o /opt/katalab/asmrun /opt/katalab/asmrun.c && rm /opt/katalab/asmrun.c
# Go without its tests and documents. The sandbox has 64 MB to write and no
# network, so the build cache is made here, for the whole standard library,
# and is read-only there: building then takes a fifth of a second. go vet
# finds the facts of the packages a solution usually imports in it as well.
COPY --from=go /usr/local/go /usr/local/go
RUN set -eu; export PATH=/usr/local/go/bin:$PATH GOCACHE=/opt/gocache GOTOOLCHAIN=local GOPROXY=off GOFLAGS=-trimpath; \
    rm -rf /usr/local/go/test /usr/local/go/doc /usr/local/go/api /usr/local/go/misc; \
    find /usr/local/go/src -name '*_test.go' -delete; \
    find /usr/local/go/src -type d -name testdata -prune -exec rm -rf {} +; \
    go build std; \
    cd /tmp; { echo 'package main'; echo 'import ('; \
      for p in bufio bytes cmp container/heap container/list container/ring errors fmt iter maps math math/big math/bits \
               math/rand/v2 os regexp slices sort strconv strings sync sync/atomic time unicode unicode/utf8 encoding/json; do \
        echo "_ \"$p\""; done; echo ')'; echo 'func main() {}'; } > warm.go; \
    go vet warm.go && go build -o warm warm.go && rm -f warm warm.go; \
    chmod -R a-w /opt/gocache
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
