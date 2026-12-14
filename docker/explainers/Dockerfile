# The tools whose output the explainers show (scripts/explainers.mjs). Rust is
# the version of the sandbox, clang the one of this Debian, Go the one of the
# backend, Java the newest with long-term support.
FROM golang:1.27-trixie AS go
FROM eclipse-temurin:25-jdk AS java

FROM rust:1.100.1-slim
RUN apt-get update && apt-get install -y --no-install-recommends clang && rm -rf /var/lib/apt/lists/* \
    && rustup target add aarch64-unknown-linux-gnu x86_64-pc-windows-msvc
COPY --from=go /usr/local/go /usr/local/go
COPY --from=java /opt/java/openjdk /opt/java
ENV PATH=/usr/local/go/bin:/opt/java/bin:$PATH GOCACHE=/tmp/go GOTOOLCHAIN=local
WORKDIR /examples
