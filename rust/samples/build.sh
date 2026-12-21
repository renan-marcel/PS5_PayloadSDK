#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
target=x86_64-unknown-freebsd
export CARGO_NET_OFFLINE=true
export RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes"
export CARGO_TARGET_DIR="$PWD/target"
archives="$CARGO_TARGET_DIR/$target/release/examples"
out=$(realpath -m "${1:-target/elf}")
mkdir -p "$out"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cargo test --locked
bash tests/host.sh
cargo build --locked --release --examples --target "$target"
object() {
    rustc --edition=2021 --target "$target" --crate-type=lib --emit=obj \
        -C panic=abort -C relocation-model=pic -C opt-level=s "$1" -o "$work/$2.o"
}
shared() {
    prospero-clang -shared -Wl,-soname="/data/$1.so" -o "$out/$1.so" "${@:2}"
}
object hello_so/a.rs a
object hello_so/b.rs b
object hello_so/test.rs test
shared librustA "$work/a.o"
shared librustB "$work/b.o" -lSceRandom
shared librusttest "$work/test.o" "$out/librustA.so" "$out/librustB.so"
object relocatable_linking/hello.rs hello
object relocatable_linking/world.rs world
ld.lld -r "$work/hello.o" "$work/world.o" -o "$work/greeting.o"

# Use the original build systems when available. The minimal Docker image
# also supports a direct link of exactly the same Rust archives.
if command -v cmake >/dev/null; then
    cmake -S hello_cmake -B "$work/cmake" -DARCHIVES="$archives" -DOUTPUT="$out"
    cmake --build "$work/cmake"
fi
if command -v meson >/dev/null && command -v ninja >/dev/null; then
    meson setup "$work/meson" hello_meson -Darchive="$archives/libhello_meson.a"
    meson compile -C "$work/meson"
    cp "$work/meson/hello_meson.elf" "$out/"
fi

for src in */main.rs hello_cmake/cpp.rs; do
    app=${src%/*}
    if [[ $src == hello_cmake/cpp.rs ]]; then app=hello_cmake_cpp; fi
    extra=()
    case "$app" in
        hello_cmake*) if [[ -d $work/cmake ]]; then continue; fi ;;
        hello_meson) if [[ -d $work/meson ]]; then continue; fi ;;
        browser) extra=(-lSceSystemService -lSceUserService) ;;
        hello_sprx) extra=(-lSceRandom) ;;
        hello_so) extra=("$out/librusttest.so") ;;
        hello_dlfcn) extra=(-rdynamic) ;;
        hwinfo) extra=(-lkernel_sys) ;;
        http2_get) extra=(-lSceNet -lSceSsl -lSceHttp2) ;;
        notify) extra=(-lSceNotification) ;;
        microphone_stream) extra=(-lps5platform -lSceAudioIn -lSceUserService) ;;
        list_files|mntinfo) extra=("$app/abi.c" -lps5platform) ;;
        relocatable_linking) extra=("$work/greeting.o") ;;
    esac
    prospero-clang -Wall -Werror -Wl,-u,main "$archives/lib$app.a" "${extra[@]}" -o "$out/$app.elf"
done
for app in */main.rs hello_cmake_cpp/main.rs; do
    elf="$out/${app%/*}.elf"
    llvm-readelf -h "$elf" | grep -q 'X86-64'
    llvm-nm --defined-only "$elf" > "$work/symbols"
    grep -q ' T main$' "$work/symbols"
    echo "OK ${elf##*/}"
done
