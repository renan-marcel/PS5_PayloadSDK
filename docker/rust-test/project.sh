#!/usr/bin/env bash
set -euo pipefail
export CARGO_NET_OFFLINE=true
if [[ $1 != ci ]]; then
    mkdir /tree
    tar xf /tmp/sdk.tar -C /tree
    bash /tree/platform/tools/setup-sdk.sh /opt/sdk "$1"
fi

mkdir -p /project/sdk
if [[ $1 == ci ]]; then
    # Test the template and both crates from the same Docker build context.
    cp -R /test/ps5-{platform,sys} /project/sdk/
else
    cp -R /tree/rust/ps5-{platform,sys} /project/sdk/
fi
cp -R "$2"/{Cargo.toml,Cargo.lock,src} /project/
cd /project
target=x86_64-unknown-freebsd
for mode in stack alloc; do
    if [[ $3 != both && $3 != "$mode" ]]; then continue; fi
    args=(--locked --no-default-features -p rust-app)
    if [[ $mode == alloc ]]; then args+=(--features alloc); fi
    cargo test "${args[@]}"
    if [[ $1 == ci ]]; then
        cargo build --release "${args[@]}"
        clang -DPROJECT -I/tree/platform/include /tools/host.c target/release/libapp.a -o /tmp/app-host
        /tmp/app-host
    fi
    RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" \
        cargo build --release "${args[@]}" --target "$target"
    prospero-clang -Wl,-u,main "target/$target/release/libapp.a" -lps5platform -o /tmp/app.elf
    llvm-readelf -l /tmp/app.elf | grep LOAD
    echo "Standalone project $mode OK"
done
