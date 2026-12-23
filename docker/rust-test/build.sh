#!/usr/bin/env bash
set -euo pipefail
mkdir /tree /out
tar xf /tmp/sdk.tar -C /tree
bash /tree/platform/tools/setup-sdk.sh /opt/sdk "$1"
PLATFORM_INCLUDE=/tree/platform/include bash /test/samples/build.sh /tmp/rust-samples
(
    cd /tmp/rust-samples
    sha256sum *.elf *.so > SHA256SUMS
    tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -czf /out/rust-samples.tar.gz *.elf *.so SHA256SUMS
)
export CARGO_NET_OFFLINE=true
export SDK_REVISION="$1"
presentation=${4:-0}
[[ "$presentation" =~ ^[012]$ ]] || exit 2
cargo test --workspace --locked
cargo check --locked -p ps5-platform --test candidate --no-default-features
cargo check --locked -p ps5-platform --test candidate --features alloc
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps -p ps5-platform -p ps5-sys --all-features
for crate in ps5_platform ps5_sys; do
    test -s "target/doc/$crate/index.html"
done
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner -czf /out/rust-api.tar.gz -C target/doc .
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
    target/release/libsuite.a -Wl,--wrap=usleep,--wrap=rename,--wrap=open,--wrap=pthread_join,--wrap=pthread_create,--wrap=ftruncate,--wrap=mkstemp -o suite-host
cat > expected.txt <<'EXPECTED'
[01/180] SUM OK
[02/180] BUFFER OK
[03/180] HEAP OK
[04/180] PS5-SYS OK
[05/180] PS5-PLATFORM OK
[06/180] APP OK
[07/180] APP HEAP OK
[08/180] FILESYSTEM OK
[09/180] THREADS OK
[10/180] TIMER OK
[11/180] CHANNEL OK
[12/180] DIRECTORY OK
[13/180] FILES OK
[14/180] LIST OK
[15/180] RENAME OK
[16/180] CLEANUP OK
[17/180] SEEK OK
[18/180] OVERWRITE OK
[19/180] APPEND OK
[20/180] TRUNCATE OK
[21/180] EOF OK
[22/180] ALIGN OK
[23/180] REALLOC OK
[24/180] FRAGMENT OK
[25/180] CROSS FREE OK
[26/180] HEAP STATS OK
[27/180] UTF8 OK
[28/180] INVALID UTF8 OK
[29/180] UTF16 OK
[30/180] PARSE OK
[31/180] FORMAT OK
[32/180] MUTEX OK
[33/180] TRYLOCK OK
[34/180] SEM COUNT OK
[35/180] SEM POST OK
[36/180] SEM THREAD OK
[37/180] F32 OK
[38/180] F64 OK
[39/180] IEEE OK
[40/180] CONVERT OK
[41/180] DOT PRODUCT OK
[42/180] ENDIAN OK
[43/180] PACK OK
[44/180] UNPACK OK
[45/180] BOUNDS OK
[46/180] BINARY FILE OK
[47/180] REALTIME OK
[48/180] RESOLUTION OK
[49/180] LEAP YEAR OK
[50/180] DURATION OK
[51/180] DEADLINE OK
[52/180] ABI LAYOUT OK
[53/180] STRUCT OK
[54/180] CALLBACK OK
[55/180] C STRING OK
[56/180] QSORT OK
[57/180] HEAP STRESS OK
[58/180] THREAD STRESS OK
[59/180] FILE STRESS OK
[60/180] INTEGRATION OK
[61/180] VERSION OK
[62/180] REPORT LIMIT OK
[63/180] REPORT UTF8 OK
[64/180] NOTIFY LIMIT OK
[65/180] NOTIFY NUL OK
[66/180] ALLOC LIMIT OK
[67/180] HEAP CLEANUP OK
[68/180] SEEK RANGE OK
[69/180] SIZE RANGE OK
[70/180] SHORT READ OK
[71/180] TIME RANGE OK
[72/180] ELAPSED OK
[73/180] FAILURE IDS OK
[74/180] RECOVERY OK
[75/180] SUMMARY OK
[76/180] PATH COMPONENT OK
[77/180] PATH BYTES OK
[78/180] PRIVATE DIR OK
[79/180] MISSING FILE OK
[80/180] EXCLUSIVE OK
[81/180] SUBDIR OK
[82/180] MOVE OK
[83/180] TREE CLEANUP OK
[84/180] CURSOR OK
[85/180] EMPTY COPY OK
[86/180] BLOCK COPY OK
[87/180] PARTIAL COPY OK
[88/180] COPY OFFSET OK
[89/180] COPY LIMIT OK
[90/180] COPY INTEGRITY OK
[91/180] QUEUE EMPTY OK
[92/180] ZERO VALUE OK
[93/180] QUEUE FULL OK
[94/180] FIFO WRAP OK
[95/180] RECV TIMEOUT OK
[96/180] SEND TIMEOUT OK
[97/180] CHANNEL CLOSE OK
[98/180] DRAIN OK
[99/180] ZERO WAIT OK
[100/180] ATOMIC COUNT OK
[101/180] PRODUCER OK
[102/180] CONSUMER OK
[103/180] SHUTDOWN OK
[104/180] TWO PRODUCERS OK
[105/180] FIFO STRESS OK
[106/180] APP STACK OK
[107/180] NO SAMPLES OK
[108/180] ZERO SAMPLE OK
[109/180] MAX SAMPLE OK
[110/180] SUM OVERFLOW OK
[111/180] UTF8 NAME OK
[112/180] BLANK NAME OK
[113/180] NUL NAME OK
[114/180] CONTROL NAME OK
[115/180] EXACT FIT OK
[116/180] SHORT OUTPUT OK
[117/180] EMPTY OUTPUT OK
[118/180] DELIVERY ERROR OK
[119/180] REUSE BUFFER OK
[120/180] HEAP PARITY OK
[121/180] REF WORKER OK
[122/180] REF RESTART OK
[123/180] FRAME ENCODE OK
[124/180] FRAME EDGES OK
[125/180] SHORT FRAME OK
[126/180] FRAME MAGIC OK
[127/180] FRAME VERSION OK
[128/180] FRAME COUNT OK
[129/180] FRAME FILE OK
[130/180] THRESHOLD OK
[131/180] NO HITS OK
[132/180] MAX SUM OK
[133/180] REF DELIVERY OK
[134/180] REF CONFIG OK
[135/180] REFERENCE APP OK
[136/180] MEMORY QUERY OK
[137/180] DIRECT TOTAL OK
[138/180] DIRECT FREE OK
[139/180] LARGEST RANGE OK
[140/180] RANGE COUNT OK
[141/180] MEMORY ABI OK
[142/180] REPORT SIZE OK
[143/180] REPORT SHORT OK
[144/180] REPORT PREFIX OK
[145/180] REPORT SHM OK
[146/180] REPORT VIEWS OK
[147/180] REPORT RANGES OK
[148/180] REPORT COMMITTED OK
[149/180] REPORT NUL OK
[150/180] REPORT BOUNDS OK
[151/180] CREATE DIR OK
[152/180] DUPLICATE DIR OK
[153/180] CREATE FILE OK
[154/180] EXCLUSIVE FILE OK
[155/180] REOPEN FILE OK
[156/180] PERSIST BINARY OK
[157/180] PERSIST SEEK OK
[158/180] PERSIST APPEND OK
[159/180] PERSIST RESIZE OK
[160/180] RENAME FILE OK
[161/180] REMOVE FILE OK
[162/180] MISSING FILE OK
[163/180] NONEMPTY DIR OK
[164/180] RENAME DIR OK
[165/180] REMOVE DIR OK
[166/180] LOCK WRITE OK
[167/180] LOCK BUSY OK
[168/180] LOCK RELEASE OK
[169/180] SHARED READ OK
[170/180] WRITER BUSY OK
[171/180] WRITER EXCLUSIVE OK
[172/180] PERMIT LIMIT OK
[173/180] PERMIT RELEASE OK
[174/180] COND TIMEOUT OK
[175/180] COND SIGNAL OK
[176/180] BARRIER ARRIVE OK
[177/180] BARRIER READY OK
[178/180] ONCE INIT OK
[179/180] ONCE REENTRY OK
[180/180] SYNC WORKER OK
TOTAL 180 | OK 180 | FALHAS 0 | PULADAS 0
EXPECTED
version=$(awk -F'"' '/^version = / {print $2; exit}' suite/Cargo.toml)
test -n "$version"
normalize() {
    # Compare the exact Cargo version, including prerelease identifiers.
    awk -v marker=" | v$version | " '
        /^(TOTAL|LOTE) / {
            pos = index($0, marker)
            if (!pos || substr($0, pos + length(marker)) !~ /^[0-9]+ms \| HEAP [0-9]+B$/) {
                print "INVALID SUMMARY: " $0
                exit 1
            }
            $0 = substr($0, 1, pos - 1)
        }
        { print }'
}
record_run() {
    local summary
    summary=$(tail -n 1 "$2")
    [[ $summary == *" | v$version | "* ]]
    [[ $summary =~ ([0-9]+)ms\ \|\ HEAP\ ([0-9]+)B$ ]]
    local elapsed=${BASH_REMATCH[1]} peak=${BASH_REMATCH[2]}
    (( peak > 0 ))
    printf '%d,%d,%d\n' "$1" "$elapsed" "$peak" >> /out/runs.csv
}
runs=${3:-10}
[[ $runs =~ ^[1-9][0-9]*$ ]] && ((runs <= 500)) || exit 2
echo 'run,elapsed_ms,peak_rust_bytes' > /out/runs.csv
timeout 15 ./suite-host | tee /out/notifications.txt
normalize < /out/notifications.txt | diff -u expected.txt -
record_run 1 /out/notifications.txt
QUICK=1 timeout 15 ./suite-host > /out/quick.txt
{ sed -n '166,180p' expected.txt; echo 'LOTE 15 | OK 15 | FALHAS 0 | PULADAS 0'; } | diff -u - <(normalize < /out/quick.txt)

# Each process starts with fresh static state and independent scheduling.
for ((run=2; run<=runs; run++)); do
    timeout 15 ./suite-host > /out/repeat.txt
    normalize < /out/repeat.txt | diff -u expected.txt -
    record_run "$run" /out/repeat.txt
done

check_failure() {
    local step=$1 failure=$2 message=$3 skip=${4:-0} status=0
    local mode=TOTAL total=180 output="/out/fail-$step.txt"
    local -a opts=()
    if ((step >= 166)); then
        mode=LOTE
        total=15
        opts=(QUICK=1)
    fi
    env "${opts[@]}" "$failure" timeout 15 ./suite-host > "$output" || status=$?
    test "$status" = "$step"
    {
        for ((i=181-total; i<=180; i++)); do
            if ((i == step)); then
                printf '[%02d/180] %s\n' "$i" "$message"
            elif ((i > step && i <= step + skip)); then
                printf '[%02d/180] PULADA\n' "$i"
            else
                sed -n "${i}p" expected.txt
            fi
        done
        printf '%s %d | OK %d | FALHAS 1 | PULADAS %d | IDs %02d\n' "$mode" "$total" "$((total-1-skip))" "$skip" "$step"
    } | diff -u - <(normalize < "$output")
}
for missed in 12 13 17 52 78; do
    check_failure "$missed" "MISS=$missed" 'NOTIFY FAIL'
done
check_failure 9 FAIL_JOIN=1 'THREADS FAIL JOIN' 171
check_failure 162 MISSING_ERROR=denied 'MISSING FAIL'
check_failure 162 MISSING_ERROR=io 'MISSING FAIL'
check_failure 136 FAIL_SIZE=1 'MEMORY FAIL SIZE' 4
check_failure 136 FAIL_MEMORY=1 'MEMORY FAIL QUERY' 4
check_failure 136 ZERO_TOTAL=1 'MEMORY FAIL ZERO TOTAL' 4
check_failure 136 INVALID_MEMORY=1 'MEMORY FAIL INVALID' 4
check_failure 144 INVALID_REPORT=1 'REPORT FAIL PLATFORM' 6
check_failure 159 FAIL_PERSIST=1 'PERSIST FAIL'
check_failure 180 FAIL_SYNC_WORKER=1 'SYNC FAIL CREATE'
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
test "$status" = 181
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
test "$(wc -l < /out/multiple.txt)" = 181
test "$(tail -n 1 /out/multiple.txt | normalize)" = 'TOTAL 180 | OK 174 | FALHAS 3 | PULADAS 3 | IDs 14 20 52'
test "$(cat /user/temp/rust-sdk-existing)" = preserve
test "$(find /user/temp -mindepth 1 | wc -l)" = 1

bash /tools/reports.sh "$version" "$1"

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
prospero-clang -DSUITE -DSUITE_MODE="$presentation" -DQUICK="${2:-0}" probe/main.c suite/directory.c suite/sync.c suite/interop.c -Wl,--wrap=pthread_join,-u,main "$lib" -lps5platform \
    -Wl,-Map=/out/suite.map -o /tmp/suite.full
# Keep local symbols in the build archive. Only remove non-runtime metadata.
llvm-nm -n /tmp/suite.full > /out/suite.linked-symbols
llvm-objcopy --discard-all /tmp/suite.full /out/suite.elf
for image in /tmp/suite.full /out/suite.elf; do
    # The "None" row lists sections outside every program segment (including DWARF).
    llvm-readelf -l -d -r --dyn-syms "$image" | sed '/^ *None /d' > "$image.runtime"
done
diff -u /tmp/suite.full.runtime /out/suite.elf.runtime
while read -r kind offset addr phys size rest; do
    if [[ $kind == LOAD ]]; then
        cmp -i "$((offset))" -n "$((size))" /tmp/suite.full /out/suite.elf
    fi
done < /tmp/suite.full.runtime
rm /out/suite.elf.runtime
llvm-nm --defined-only "$lib" > /out/suite.symbols
grep -E ' T main$' /out/suite.symbols
cd /out
{
    printf 'version=%s runs=%d quick_elf=%s elf_bytes=%s\n' "$version" "$runs" "${2:-0}" "$(stat -c %s suite.elf)"
    printf 'presentation=%d\n' "$presentation"
    tail -n +2 runs.csv | sort -t, -k2,2n | awk -F, -v expected="$runs" '
        { t[NR]=$2; if ($3>peak) peak=$3 }
        END {
            if (NR != expected) exit 1
            median=(t[int((NR+1)/2)]+t[int((NR+2)/2)])/2
            printf "host_ms_min=%d median=%.1f max=%d peak_rust_bytes=%d\n", t[1],median,t[NR],peak
        }'
    uname -smr
} > stability.txt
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
sha256sum *.elf rust-api.tar.gz rust-samples.tar.gz > SHA256SUMS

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
