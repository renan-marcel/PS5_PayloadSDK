FROM ps5-rust-test:local AS build
RUN apt-get update && apt-get install -y --no-install-recommends git && rm -rf /var/lib/apt/lists/*
ADD native.tar /vk/
RUN sed -i 's/\r$//' /vk/runtime/libc.prx.sha256 /vk/tooling/native/runtime/*.txt && bash /vk/tools/rebuild-libc.sh
ARG REVISION
ADD sdk.tar /tree/
RUN bash /tree/platform/tools/setup-sdk.sh /opt/sdk "$REVISION"
WORKDIR /tree/rust
RUN SDK_REVISION="$REVISION" RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" cargo build --offline --locked --release -p suite --target x86_64-unknown-freebsd
RUN bash /tree/docker/rust-test/title.sh "$REVISION"
FROM scratch
COPY --from=build /out/ /
