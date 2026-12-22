#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
cargo build --locked --release --examples
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
clang -Wall -Werror -I"${PLATFORM_INCLUDE:-../../platform/include}" -c tests/host.c -o "$tmp/host.o"
clang -c tests/random.c -o "$tmp/random.o"
clang -shared -fPIC tests/random.c -o "$tmp/libSceRandom.sprx"
for file in hello_so/{a,b,test}.rs relocatable_linking/{hello,world}.rs; do
    rustc --edition=2021 --crate-type lib -C panic=abort --emit=obj -O "$file" -o "$tmp/$(basename "$file" .rs).o"
done
for src in */main.rs hello_cmake_cpp/main.rs; do
    name=$(dirname "$src")
    clang -pthread -rdynamic -Wl,--wrap=mkstemp -Wl,-u,main "$tmp"/*.o \
        "target/release/examples/lib$name.a" -o "$tmp/$name"
done
export LD_LIBRARY_PATH="$tmp"
mkdir -p "$tmp/files/sub"
cd "$tmp/files"
touch sub/item
ln -s . loop
expect(){
    local text=$1 app=$2
    shift 2
    timeout 5 "$tmp/$app" "$@" > "$tmp/result"
    grep -Fq -- "$text" "$tmp/result" || { cat "$tmp/result"; exit 1; }
    echo "HOST OK $app"
}
expect "Hello, world!" hello_world
expect "notify_debug: Test" notify_debug Test
expect "Hello World!" notify
expect "argument two" hello_argv first "argument two"
expect "Hello, Renan" hello_stdio <<<Renan
expect "Hello, anonymous" hello_stdio </dev/null
expect "payload.counter=1" hello_kenv
expect "https://example.org/" browser
expect "OKOK" http2_get
expect "3000 MHz" hwinfo
ALLOW_SERIAL=1 expect test-id hwinfo --serial
expect "second=30 frames=480000 peak=32768 mean-square=1073741824" microphone_stream
expect "./sub/item" list_files
expect "/mock" mntinfo
expect "Hello, world!" install_app
expect "Temporary file access OK" test_privileges
expect "pid:" arbitrary_syscall
expect "PPID" ps
expect "Hello World!" relocatable_linking
expect "Hello, world!" hello_meson
expect "cmake, pid" hello_cmake
expect "1 2 3 4 5" hello_cmake_cpp
expect "Caught exception: 42" hello_cxx
expect "Caught exception: 1337" hello_cxx23
for app in hello_so hello_sprx hello_dlfcn; do expect "ab ab ab ab" "$app"; done
for app in hello_world http2_get microphone_stream; do
    status=0
    SAMPLE_FAIL=1 timeout 5 "$tmp/$app" || status=$?
    test "$status" = 1
done
echo "Host error paths OK"
