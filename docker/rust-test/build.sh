#!/usr/bin/env bash
set -euo pipefail
mkdir /tree /out
tar xf /tmp/sdk.tar -C /tree
bash /tree/platform/tools/setup-sdk.sh /opt/sdk "$1"
export CARGO_NET_OFFLINE=true
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p ps5-platform -p ps5-sys --all-features
tar czf /out/rust-api.tar.gz -C target/doc .
{ rustc -Vv; cargo -V; prospero-clang --version; } > /out/toolchain.txt
cargo tree --locked -p suite -e features > /out/features.txt
prospero-clang -DABI_ONLY -fsyntax-only /tools/host.c
cargo build --release --locked -p starter
clang -I/tree/platform/include /tools/host.c target/release/libstarter.a -o starter-host
./starter-host
for attempt in 1 2 3; do
    status=0
    FAIL_ALLOC=$attempt ./starter-host || status=$?
    test "$status" = 1
done

cargo build --release --locked -p filesystem
clang /tools/filesystem.c target/release/libfilesystem.a -o filesystem-host
test ! -e /user/temp
status=0
EXPECTED="FS FAIL CREATE" ./filesystem-host || status=$?
test "$status" = 1
mkdir -p /user/temp
printf 'preserve' > /user/temp/rust-sdk-existing
EXPECTED="Rust - FILESYSTEM OK" ./filesystem-host
test "$(cat /user/temp/rust-sdk-existing)" = preserve
test "$(find /user/temp -mindepth 1 | wc -l)" = 1

cargo build --release --locked -p threads
clang -pthread /tools/threads.c target/release/libthreads.a \
    -Wl,--wrap=pthread_create,--wrap=pthread_join -o threads-host
EXPECTED="Rust - THREADS OK" timeout 10 ./threads-host
for reason in CREATE HEAP; do
    status=0
    env "FAIL_$reason=1" EXPECTED="THREADS FAIL $reason" timeout 10 ./threads-host || status=$?
    test "$status" = 1
done

prospero-clang -DABI_ONLY -fsyntax-only /tools/timer.c
cargo build --release --locked -p timer
clang /tools/filesystem.c /tools/timer.c target/release/libtimer.a \
    -Wl,--wrap=clock_gettime,--wrap=nanosleep -o timer-host
EXPECTED="Rust - TIMER OK" timeout 10 ./timer-host
for reason in CLOCK SLEEP SHORT; do
    status=0
    env "FAIL_$reason=1" EXPECTED="TIMER FAIL $reason" timeout 10 ./timer-host || status=$?
    test "$status" = 1
done

cargo build --release --locked -p suite
clang -pthread -DSUITE -I/tree/platform/include /tools/host.c probe/main.c suite/directory.c suite/sync.c suite/interop.c \
    target/release/libsuite.a -Wl,--wrap=usleep,--wrap=pthread_create,--wrap=ftruncate,--wrap=mkstemp -o suite-host
cat > expected.txt <<'EXPECTED'
[01/60] SUM OK
[02/60] BUFFER OK
[03/60] HEAP OK
[04/60] PS5-SYS OK
[05/60] PS5-PLATFORM OK
[06/60] APP OK
[07/60] APP HEAP OK
[08/60] FILESYSTEM OK
[09/60] THREADS OK
[10/60] TIMER OK
[11/60] CHANNEL OK
[12/60] DIRECTORY OK
[13/60] FILES OK
[14/60] LIST OK
[15/60] RENAME OK
[16/60] CLEANUP OK
[17/60] SEEK OK
[18/60] OVERWRITE OK
[19/60] APPEND OK
[20/60] TRUNCATE OK
[21/60] EOF OK
[22/60] ALIGN OK
[23/60] REALLOC OK
[24/60] FRAGMENT OK
[25/60] CROSS FREE OK
[26/60] HEAP STATS OK
[27/60] UTF8 OK
[28/60] INVALID UTF8 OK
[29/60] UTF16 OK
[30/60] PARSE OK
[31/60] FORMAT OK
[32/60] MUTEX OK
[33/60] TRYLOCK OK
[34/60] SEM COUNT OK
[35/60] SEM POST OK
[36/60] SEM THREAD OK
[37/60] F32 OK
[38/60] F64 OK
[39/60] IEEE OK
[40/60] CONVERT OK
[41/60] DOT PRODUCT OK
[42/60] ENDIAN OK
[43/60] PACK OK
[44/60] UNPACK OK
[45/60] BOUNDS OK
[46/60] BINARY FILE OK
[47/60] REALTIME OK
[48/60] RESOLUTION OK
[49/60] LEAP YEAR OK
[50/60] DURATION OK
[51/60] DEADLINE OK
[52/60] ABI LAYOUT OK
[53/60] STRUCT OK
[54/60] CALLBACK OK
[55/60] C STRING OK
[56/60] QSORT OK
[57/60] HEAP STRESS OK
[58/60] THREAD STRESS OK
[59/60] FILE STRESS OK
[60/60] INTEGRATION OK
TOTAL 60 | OK 60 | FALHAS 0 | PULADAS 0
EXPECTED
timeout 15 ./suite-host | tee /out/notifications.txt
diff -u expected.txt /out/notifications.txt
QUICK=1 timeout 15 ./suite-host > /out/quick.txt
{ sed -n '57,60p' expected.txt; echo 'LOTE 4 | OK 4 | FALHAS 0 | PULADAS 0'; } | diff -u - /out/quick.txt

check_failure() {
    local step=$1 failure=$2 message=$3 skip=${4:-0} status=0
    local mode=TOTAL total=60 output="/out/fail-$step.txt"
    local -a opts=()
    if ((step >= 57)); then
        mode=LOTE
        total=4
        opts=(QUICK=1)
    fi
    env "${opts[@]}" "$failure" timeout 15 ./suite-host > "$output" || status=$?
    test "$status" = "$step"
    {
        for ((i=61-total; i<=60; i++)); do
            if ((i == step)); then
                printf '[%02d/60] %s\n' "$i" "$message"
            elif ((i > step && i <= step + skip)); then
                printf '[%02d/60] PULADA\n' "$i"
            else
                sed -n "${i}p" expected.txt
            fi
        done
        printf '%s %d | OK %d | FALHAS 1 | PULADAS %d | IDs %02d\n' "$mode" "$total" "$((total-1-skip))" "$skip" "$step"
    } | diff -u - "$output"
}
check_failure 57 FAIL_ALLOC=1 'FRAGMENT FAIL SLOTS'
check_failure 58 FAIL_WORKER=1 'STRESS FAIL CREATE'
check_failure 59 FAIL_IO=1 'FILE STRESS FAIL CREATE'
check_failure 60 FAIL_INTEGRATION=1 'STRESS FAIL FILE'
check_failure 52 FAIL_LAYOUT=1 'ABI LAYOUT FAIL' 1
check_failure 36 FAIL_SYNC=1 'SYNC FAIL CREATE'
check_failure 23 FAIL_REALLOC=1 'REALLOC FAIL ALLOC'
check_failure 25 FAIL_CROSS=1 'CROSS FAIL CREATE'
check_failure 26 FAIL_STATS=1 'STATS FAIL GROW'
check_failure 20 FAIL_RESIZE=1 'TRUNCATE FAIL RESIZE' 1
check_failure 14 FAIL_LIST=1 'LIST FAIL OPEN/READ' 1
check_failure 11 FAIL_CHANNEL=1 'CHANNEL FAIL CREATE'
check_failure 3 FAIL_ALLOC=1 'HEAP FAIL VEC'
check_failure 4 FAIL_NOTIFY=1 'NOTIFY FAIL'
status=0
FAIL_LIST=1 FAIL_RESIZE=1 FAIL_LAYOUT=1 timeout 15 ./suite-host > /out/multiple.txt || status=$?
test "$status" = 14
test "$(wc -l < /out/multiple.txt)" = 61
test "$(tail -n 1 /out/multiple.txt)" = 'TOTAL 60 | OK 54 | FALHAS 3 | PULADAS 3 | IDs 14 20 52'
test "$(cat /user/temp/rust-sdk-existing)" = preserve
test "$(find /user/temp -mindepth 1 | wc -l)" = 1

target=x86_64-unknown-freebsd
for app in hello-rust starter filesystem threads timer; do
    RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" \
        cargo build --locked --release -p "$app" --target "$target"
done
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" \
    cargo build --locked --release -p suite --target "$target"
lib="target/$target/release/libsuite.a"
prospero-clang -DSUITE -DQUICK="${2:-0}" probe/main.c suite/directory.c suite/sync.c suite/interop.c -Wl,-u,main "$lib" -lps5platform \
    -Wl,-Map=/out/suite.map -o /out/suite.elf
llvm-nm --defined-only "$lib" > /out/suite.symbols
grep -E ' T main$' /out/suite.symbols
cd /out
for symbol in main rust_buffer_test c_fill rust_sum ps5_heap_stats ps5_heap_memalign; do
    grep -E " $symbol$" suite.map
done
for file in *.elf; do
    llvm-readelf -h -l -d -r -s "$file" > "$file.txt"
    loads=0
    while read -r kind offset address rest; do
        if [[ $kind == LOAD ]]; then
            loads=$((loads + 1))
            if (( (offset | address) % 0x4000 )); then
                echo "Unaligned LOAD in $file" >&2
                exit 1
            fi
        fi
    done < "$file.txt"
    test "$loads" -ge 1
done
printf '%s\n' "$1" > sdk-revision.txt
sha256sum *.elf > SHA256SUMS

cd /test
cd probe
for feature in buffer heap sys platform; do
    case "$feature" in
        buffer) flags=(-DBUFFER_TEST); opts=() ;;
        heap) flags+=(-DHEAP_TEST); opts=(--features heap) ;;
        sys) flags+=(-DSYS_TEST); opts=(--features sys) ;;
        platform) flags+=(-DPLATFORM_TEST); opts=(--features platform) ;;
    esac
    CARGO_PROFILE_RELEASE_LTO=fat cargo build --locked --release "${opts[@]}"
    clang "${flags[@]}" main.c target/release/librust_probe.a -o probe-host
    ./probe-host
done
