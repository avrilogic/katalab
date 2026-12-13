# The tools whose output the explainers show (scripts/explainers.mjs). Rust is
# the version of the sandbox, clang the one of this Debian.
FROM rust:1.100.1-slim
RUN apt-get update && apt-get install -y --no-install-recommends clang && rm -rf /var/lib/apt/lists/*
WORKDIR /examples
