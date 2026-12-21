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
[01/105] SUM OK
[02/105] BUFFER OK
[03/105] HEAP OK
[04/105] PS5-SYS OK
[05/105] PS5-PLATFORM OK
[06/105] APP OK
[07/105] APP HEAP OK
[08/105] FILESYSTEM OK
[09/105] THREADS OK
[10/105] TIMER OK
[11/105] CHANNEL OK
[12/105] DIRECTORY OK
[13/105] FILES OK
[14/105] LIST OK
[15/105] RENAME OK
[16/105] CLEANUP OK
[17/105] SEEK OK
[18/105] OVERWRITE OK
[19/105] APPEND OK
[20/105] TRUNCATE OK
[21/105] EOF OK
[22/105] ALIGN OK
[23/105] REALLOC OK
[24/105] FRAGMENT OK
[25/105] CROSS FREE OK
[26/105] HEAP STATS OK
[27/105] UTF8 OK
[28/105] INVALID UTF8 OK
[29/105] UTF16 OK
[30/105] PARSE OK
[31/105] FORMAT OK
[32/105] MUTEX OK
[33/105] TRYLOCK OK
[34/105] SEM COUNT OK
[35/105] SEM POST OK
[36/105] SEM THREAD OK
[37/105] F32 OK
[38/105] F64 OK
[39/105] IEEE OK
[40/105] CONVERT OK
[41/105] DOT PRODUCT OK
[42/105] ENDIAN OK
[43/105] PACK OK
[44/105] UNPACK OK
[45/105] BOUNDS OK
[46/105] BINARY FILE OK
[47/105] REALTIME OK
[48/105] RESOLUTION OK
[49/105] LEAP YEAR OK
[50/105] DURATION OK
[51/105] DEADLINE OK
[52/105] ABI LAYOUT OK
[53/105] STRUCT OK
[54/105] CALLBACK OK
[55/105] C STRING OK
[56/105] QSORT OK
[57/105] HEAP STRESS OK
[58/105] THREAD STRESS OK
[59/105] FILE STRESS OK
[60/105] INTEGRATION OK
[61/105] VERSION OK
[62/105] REPORT LIMIT OK
[63/105] REPORT UTF8 OK
[64/105] NOTIFY LIMIT OK
[65/105] NOTIFY NUL OK
[66/105] ALLOC LIMIT OK
[67/105] HEAP CLEANUP OK
[68/105] SEEK RANGE OK
[69/105] SIZE RANGE OK
[70/105] SHORT READ OK
[71/105] TIME RANGE OK
[72/105] ELAPSED OK
[73/105] FAILURE IDS OK
[74/105] RECOVERY OK
[75/105] SUMMARY OK
[76/105] PATH COMPONENT OK
[77/105] PATH BYTES OK
[78/105] PRIVATE DIR OK
[79/105] MISSING FILE OK
[80/105] EXCLUSIVE OK
[81/105] SUBDIR OK
[82/105] MOVE OK
[83/105] TREE CLEANUP OK
[84/105] CURSOR OK
[85/105] EMPTY COPY OK
[86/105] BLOCK COPY OK
[87/105] PARTIAL COPY OK
[88/105] COPY OFFSET OK
[89/105] COPY LIMIT OK
[90/105] COPY INTEGRITY OK
[91/105] QUEUE EMPTY OK
[92/105] ZERO VALUE OK
[93/105] QUEUE FULL OK
[94/105] FIFO WRAP OK
[95/105] RECV TIMEOUT OK
[96/105] SEND TIMEOUT OK
[97/105] CHANNEL CLOSE OK
[98/105] DRAIN OK
[99/105] ZERO WAIT OK
[100/105] ATOMIC COUNT OK
[101/105] PRODUCER OK
[102/105] CONSUMER OK
[103/105] SHUTDOWN OK
[104/105] TWO PRODUCERS OK
[105/105] FIFO STRESS OK
TOTAL 105 | OK 105 | FALHAS 0 | PULADAS 0
EXPECTED
normalize() {
    sed -E 's/ \| v0\.6\.0-dev \| [0-9]+ms$//'
}
timeout 15 ./suite-host | tee /out/notifications.txt
normalize < /out/notifications.txt | diff -u expected.txt -
QUICK=1 timeout 15 ./suite-host > /out/quick.txt
{ sed -n '91,105p' expected.txt; echo 'LOTE 15 | OK 15 | FALHAS 0 | PULADAS 0'; } | diff -u - <(normalize < /out/quick.txt)

# Repeat the concurrent batch under independent process scheduling.
for run in {2..10}; do
    QUICK=1 timeout 15 ./suite-host > /out/quick-repeat.txt
    diff -u <(normalize < /out/quick.txt) <(normalize < /out/quick-repeat.txt)
done

check_failure() {
    local step=$1 failure=$2 message=$3 skip=${4:-0} status=0
    local mode=TOTAL total=105 output="/out/fail-$step.txt"
    local -a opts=()
    if ((step >= 91)); then
        mode=LOTE
        total=15
        opts=(QUICK=1)
    fi
    env "${opts[@]}" "$failure" timeout 15 ./suite-host > "$output" || status=$?
    test "$status" = "$step"
    {
        for ((i=106-total; i<=105; i++)); do
            if ((i == step)); then
                printf '[%02d/105] %s\n' "$i" "$message"
            elif ((i > step && i <= step + skip)); then
                printf '[%02d/105] PULADA\n' "$i"
            else
                sed -n "${i}p" expected.txt
            fi
        done
        printf '%s %d | OK %d | FALHAS 1 | PULADAS %d | IDs %02d\n' "$mode" "$total" "$((total-1-skip))" "$skip" "$step"
    } | diff -u - <(normalize < "$output")
}
check_failure 104 FAIL_SECOND=1 'QUEUE FAIL CREATE'
check_failure 81 FAIL_SUBDIR=1 'SUBDIR FAIL CREATE' 1
check_failure 87 FAIL_COPY=1 'COPY FAIL CREATE'
check_failure 61 FAIL_VERSION=1 'NOTIFY FAIL'
check_failure 67 FAIL_CLEANUP=1 'HEAP CLEANUP FAIL ALLOC'
status=0
QUICK=1 FAIL_SUMMARY=1 timeout 15 ./suite-host > /out/no-summary.txt || status=$?
test "$status" = 106
test "$(wc -l < /out/no-summary.txt)" = 15
check_failure 57 FAIL_FRAGMENT=1 'FRAGMENT FAIL SLOTS'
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
test "$(wc -l < /out/multiple.txt)" = 106
test "$(tail -n 1 /out/multiple.txt | normalize)" = 'TOTAL 105 | OK 99 | FALHAS 3 | PULADAS 3 | IDs 14 20 52'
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
