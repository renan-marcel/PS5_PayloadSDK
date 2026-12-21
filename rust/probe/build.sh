set -eu
target=x86_64-unknown-freebsd
export CARGO_NET_OFFLINE=true
rustc -vV
cargo -V
prospero-clang --version
prospero-clang -DPS5_NOTIFY -DBASELINE main.c -o baseline.elf
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" cargo build --release --target "$target"
lib="target/$target/release/librust_probe.a"
llvm-nm --defined-only "$lib" | grep ' rust_sum$'
prospero-clang -DPS5_NOTIFY main.c "$lib" -Wl,-Map=mixed.map -o mixed.elf
prospero-clang -DPS5_NOTIFY -DBUFFER_TEST main.c "$lib" -Wl,-Map=buffer.map -o buffer.elf
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" CARGO_PROFILE_RELEASE_LTO=fat cargo build --release --features heap --target "$target"
prospero-clang -DPS5_NOTIFY -DBUFFER_TEST -DHEAP_TEST main.c "$lib" -lps5platform -Wl,-Map=heap.map -o heap.elf
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" CARGO_PROFILE_RELEASE_LTO=fat cargo build --release --features sys --target "$target"
prospero-clang -DPS5_NOTIFY -DBUFFER_TEST -DHEAP_TEST -DSYS_TEST main.c "$lib" -lps5platform -Wl,-Map=sys.map -o sys.elf
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" CARGO_PROFILE_RELEASE_LTO=fat cargo build --release --features platform --target "$target"
prospero-clang -DPS5_NOTIFY -DBUFFER_TEST -DHEAP_TEST -DSYS_TEST -DPLATFORM_TEST main.c "$lib" -lps5platform -Wl,-Map=platform.map -o platform.elf
for f in baseline.elf mixed.elf buffer.elf heap.elf sys.elf platform.elf; do
    llvm-readelf -h -l -d -r -s "$f" > "$f.txt"
done
diff -u baseline.elf.txt mixed.elf.txt || test "$?" = 1
