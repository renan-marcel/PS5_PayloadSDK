FROM rust:1.91-slim-trixie
RUN rustup target add x86_64-unknown-freebsd
RUN apt-get update && apt-get install -y --no-install-recommends clang-19 llvm-19 lld-19 wget unzip make && rm -rf /var/lib/apt/lists/*
ENV PATH="/opt/sdk/bin:/usr/lib/llvm-19/bin:${PATH}"
WORKDIR /test
COPY rust/ ./
RUN cargo fetch --locked
COPY docker/rust-test/*.sh docker/rust-test/*.c /tools/
RUN sed -i 's/\r$//' /tools/*.sh probe/build.sh samples/build.sh samples/tests/host.sh
