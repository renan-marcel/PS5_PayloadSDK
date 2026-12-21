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

cargo build --release --locked -p reference
clang -pthread -DREFERENCE -I/tree/platform/include /tools/host.c target/release/libreference.a -o reference-host
timeout 10 ./reference-host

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
[01/135] SUM OK
[02/135] BUFFER OK
[03/135] HEAP OK
[04/135] PS5-SYS OK
[05/135] PS5-PLATFORM OK
[06/135] APP OK
[07/135] APP HEAP OK
[08/135] FILESYSTEM OK
[09/135] THREADS OK
[10/135] TIMER OK
[11/135] CHANNEL OK
[12/135] DIRECTORY OK
[13/135] FILES OK
[14/135] LIST OK
[15/135] RENAME OK
[16/135] CLEANUP OK
[17/135] SEEK OK
[18/135] OVERWRITE OK
[19/135] APPEND OK
[20/135] TRUNCATE OK
[21/135] EOF OK
[22/135] ALIGN OK
[23/135] REALLOC OK
[24/135] FRAGMENT OK
[25/135] CROSS FREE OK
[26/135] HEAP STATS OK
[27/135] UTF8 OK
[28/135] INVALID UTF8 OK
[29/135] UTF16 OK
[30/135] PARSE OK
[31/135] FORMAT OK
[32/135] MUTEX OK
[33/135] TRYLOCK OK
[34/135] SEM COUNT OK
[35/135] SEM POST OK
[36/135] SEM THREAD OK
[37/135] F32 OK
[38/135] F64 OK
[39/135] IEEE OK
[40/135] CONVERT OK
[41/135] DOT PRODUCT OK
[42/135] ENDIAN OK
[43/135] PACK OK
[44/135] UNPACK OK
[45/135] BOUNDS OK
[46/135] BINARY FILE OK
[47/135] REALTIME OK
[48/135] RESOLUTION OK
[49/135] LEAP YEAR OK
[50/135] DURATION OK
[51/135] DEADLINE OK
[52/135] ABI LAYOUT OK
[53/135] STRUCT OK
[54/135] CALLBACK OK
[55/135] C STRING OK
[56/135] QSORT OK
[57/135] HEAP STRESS OK
[58/135] THREAD STRESS OK
[59/135] FILE STRESS OK
[60/135] INTEGRATION OK
[61/135] VERSION OK
[62/135] REPORT LIMIT OK
[63/135] REPORT UTF8 OK
[64/135] NOTIFY LIMIT OK
[65/135] NOTIFY NUL OK
[66/135] ALLOC LIMIT OK
[67/135] HEAP CLEANUP OK
[68/135] SEEK RANGE OK
[69/135] SIZE RANGE OK
[70/135] SHORT READ OK
[71/135] TIME RANGE OK
[72/135] ELAPSED OK
[73/135] FAILURE IDS OK
[74/135] RECOVERY OK
[75/135] SUMMARY OK
[76/135] PATH COMPONENT OK
[77/135] PATH BYTES OK
[78/135] PRIVATE DIR OK
[79/135] MISSING FILE OK
[80/135] EXCLUSIVE OK
[81/135] SUBDIR OK
[82/135] MOVE OK
[83/135] TREE CLEANUP OK
[84/135] CURSOR OK
[85/135] EMPTY COPY OK
[86/135] BLOCK COPY OK
[87/135] PARTIAL COPY OK
[88/135] COPY OFFSET OK
[89/135] COPY LIMIT OK
[90/135] COPY INTEGRITY OK
[91/135] QUEUE EMPTY OK
[92/135] ZERO VALUE OK
[93/135] QUEUE FULL OK
[94/135] FIFO WRAP OK
[95/135] RECV TIMEOUT OK
[96/135] SEND TIMEOUT OK
[97/135] CHANNEL CLOSE OK
[98/135] DRAIN OK
[99/135] ZERO WAIT OK
[100/135] ATOMIC COUNT OK
[101/135] PRODUCER OK
[102/135] CONSUMER OK
[103/135] SHUTDOWN OK
[104/135] TWO PRODUCERS OK
[105/135] FIFO STRESS OK
[106/135] APP STACK OK
[107/135] NO SAMPLES OK
[108/135] ZERO SAMPLE OK
[109/135] MAX SAMPLE OK
[110/135] SUM OVERFLOW OK
[111/135] UTF8 NAME OK
[112/135] BLANK NAME OK
[113/135] NUL NAME OK
[114/135] CONTROL NAME OK
[115/135] EXACT FIT OK
[116/135] SHORT OUTPUT OK
[117/135] EMPTY OUTPUT OK
[118/135] DELIVERY ERROR OK
[119/135] REUSE BUFFER OK
[120/135] HEAP PARITY OK
[121/135] REF WORKER OK
[122/135] REF RESTART OK
[123/135] FRAME ENCODE OK
[124/135] FRAME EDGES OK
[125/135] SHORT FRAME OK
[126/135] FRAME MAGIC OK
[127/135] FRAME VERSION OK
[128/135] FRAME COUNT OK
[129/135] FRAME FILE OK
[130/135] THRESHOLD OK
[131/135] NO HITS OK
[132/135] MAX SUM OK
[133/135] REF DELIVERY OK
[134/135] REF CONFIG OK
[135/135] REFERENCE APP OK
TOTAL 135 | OK 135 | FALHAS 0 | PULADAS 0
EXPECTED
normalize() {
    sed -E 's/ \| v0\.8\.0-dev \| [0-9]+ms$//'
}
timeout 15 ./suite-host | tee /out/notifications.txt
normalize < /out/notifications.txt | diff -u expected.txt -
QUICK=1 timeout 15 ./suite-host > /out/quick.txt
{ sed -n '121,135p' expected.txt; echo 'LOTE 15 | OK 15 | FALHAS 0 | PULADAS 0'; } | diff -u - <(normalize < /out/quick.txt)

# Repeat the concurrent batch under independent process scheduling.
for run in {2..10}; do
    timeout 15 ./suite-host > /out/repeat.txt
    diff -u <(normalize < /out/notifications.txt) <(normalize < /out/repeat.txt)
done

check_failure() {
    local step=$1 failure=$2 message=$3 skip=${4:-0} status=0
    local mode=TOTAL total=135 output="/out/fail-$step.txt"
    local -a opts=()
    if ((step >= 121)); then
        mode=LOTE
        total=15
        opts=(QUICK=1)
    fi
    env "${opts[@]}" "$failure" timeout 15 ./suite-host > "$output" || status=$?
    test "$status" = "$step"
    {
        for ((i=136-total; i<=135; i++)); do
            if ((i == step)); then
                printf '[%02d/135] %s\n' "$i" "$message"
            elif ((i > step && i <= step + skip)); then
                printf '[%02d/135] PULADA\n' "$i"
            else
                sed -n "${i}p" expected.txt
            fi
        done
        printf '%s %d | OK %d | FALHAS 1 | PULADAS %d | IDs %02d\n' "$mode" "$total" "$((total-1-skip))" "$skip" "$step"
    } | diff -u - <(normalize < "$output")
}
check_failure 121 FAIL_REF_WORKER=1 'REF FAIL CREATE'
check_failure 129 FAIL_REF_FILE=1 'REF FAIL FILE'
check_failure 120 FAIL_PROJECT=1 'PROJECT FAIL ALLOC'
check_failure 104 FAIL_SECOND=1 'QUEUE FAIL CREATE'
check_failure 81 FAIL_SUBDIR=1 'SUBDIR FAIL CREATE' 1
check_failure 87 FAIL_COPY=1 'COPY FAIL CREATE'
check_failure 61 FAIL_VERSION=1 'NOTIFY FAIL'
check_failure 67 FAIL_CLEANUP=1 'HEAP CLEANUP FAIL ALLOC'
status=0
QUICK=1 FAIL_SUMMARY=1 timeout 15 ./suite-host > /out/no-summary.txt || status=$?
test "$status" = 136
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
test "$(wc -l < /out/multiple.txt)" = 136
test "$(tail -n 1 /out/multiple.txt | normalize)" = 'TOTAL 135 | OK 129 | FALHAS 3 | PULADAS 3 | IDs 14 20 52'
test "$(cat /user/temp/rust-sdk-existing)" = preserve
test "$(find /user/temp -mindepth 1 | wc -l)" = 1

bash /tools/project.sh ci /test/template both
target=x86_64-unknown-freebsd
for app in hello-rust starter filesystem threads timer reference; do
    RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" \
        cargo build --locked --release -p "$app" --target "$target"
done
RUSTFLAGS="-C relocation-model=pic -C force-unwind-tables=yes" \
    cargo build --locked --release -p suite --target "$target"
prospero-clang -Wl,-u,main "target/$target/release/libreference.a" -lps5platform -o /tmp/reference.elf
llvm-readelf -l /tmp/reference.elf | grep LOAD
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
