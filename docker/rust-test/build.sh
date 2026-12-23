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
[01/195] SUM OK
[02/195] BUFFER OK
[03/195] HEAP OK
[04/195] PS5-SYS OK
[05/195] PS5-PLATFORM OK
[06/195] APP OK
[07/195] APP HEAP OK
[08/195] FILESYSTEM OK
[09/195] THREADS OK
[10/195] TIMER OK
[11/195] CHANNEL OK
[12/195] DIRECTORY OK
[13/195] FILES OK
[14/195] LIST OK
[15/195] RENAME OK
[16/195] CLEANUP OK
[17/195] SEEK OK
[18/195] OVERWRITE OK
[19/195] APPEND OK
[20/195] TRUNCATE OK
[21/195] EOF OK
[22/195] ALIGN OK
[23/195] REALLOC OK
[24/195] FRAGMENT OK
[25/195] CROSS FREE OK
[26/195] HEAP STATS OK
[27/195] UTF8 OK
[28/195] INVALID UTF8 OK
[29/195] UTF16 OK
[30/195] PARSE OK
[31/195] FORMAT OK
[32/195] MUTEX OK
[33/195] TRYLOCK OK
[34/195] SEM COUNT OK
[35/195] SEM POST OK
[36/195] SEM THREAD OK
[37/195] F32 OK
[38/195] F64 OK
[39/195] IEEE OK
[40/195] CONVERT OK
[41/195] DOT PRODUCT OK
[42/195] ENDIAN OK
[43/195] PACK OK
[44/195] UNPACK OK
[45/195] BOUNDS OK
[46/195] BINARY FILE OK
[47/195] REALTIME OK
[48/195] RESOLUTION OK
[49/195] LEAP YEAR OK
[50/195] DURATION OK
[51/195] DEADLINE OK
[52/195] ABI LAYOUT OK
[53/195] STRUCT OK
[54/195] CALLBACK OK
[55/195] C STRING OK
[56/195] QSORT OK
[57/195] HEAP STRESS OK
[58/195] THREAD STRESS OK
[59/195] FILE STRESS OK
[60/195] INTEGRATION OK
[61/195] VERSION OK
[62/195] REPORT LIMIT OK
[63/195] REPORT UTF8 OK
[64/195] NOTIFY LIMIT OK
[65/195] NOTIFY NUL OK
[66/195] ALLOC LIMIT OK
[67/195] HEAP CLEANUP OK
[68/195] SEEK RANGE OK
[69/195] SIZE RANGE OK
[70/195] SHORT READ OK
[71/195] TIME RANGE OK
[72/195] ELAPSED OK
[73/195] FAILURE IDS OK
[74/195] RECOVERY OK
[75/195] SUMMARY OK
[76/195] PATH COMPONENT OK
[77/195] PATH BYTES OK
[78/195] PRIVATE DIR OK
[79/195] MISSING FILE OK
[80/195] EXCLUSIVE OK
[81/195] SUBDIR OK
[82/195] MOVE OK
[83/195] TREE CLEANUP OK
[84/195] CURSOR OK
[85/195] EMPTY COPY OK
[86/195] BLOCK COPY OK
[87/195] PARTIAL COPY OK
[88/195] COPY OFFSET OK
[89/195] COPY LIMIT OK
[90/195] COPY INTEGRITY OK
[91/195] QUEUE EMPTY OK
[92/195] ZERO VALUE OK
[93/195] QUEUE FULL OK
[94/195] FIFO WRAP OK
[95/195] RECV TIMEOUT OK
[96/195] SEND TIMEOUT OK
[97/195] CHANNEL CLOSE OK
[98/195] DRAIN OK
[99/195] ZERO WAIT OK
[100/195] ATOMIC COUNT OK
[101/195] PRODUCER OK
[102/195] CONSUMER OK
[103/195] SHUTDOWN OK
[104/195] TWO PRODUCERS OK
[105/195] FIFO STRESS OK
[106/195] APP STACK OK
[107/195] NO SAMPLES OK
[108/195] ZERO SAMPLE OK
[109/195] MAX SAMPLE OK
[110/195] SUM OVERFLOW OK
[111/195] UTF8 NAME OK
[112/195] BLANK NAME OK
[113/195] NUL NAME OK
[114/195] CONTROL NAME OK
[115/195] EXACT FIT OK
[116/195] SHORT OUTPUT OK
[117/195] EMPTY OUTPUT OK
[118/195] DELIVERY ERROR OK
[119/195] REUSE BUFFER OK
[120/195] HEAP PARITY OK
[121/195] REF WORKER OK
[122/195] REF RESTART OK
[123/195] FRAME ENCODE OK
[124/195] FRAME EDGES OK
[125/195] SHORT FRAME OK
[126/195] FRAME MAGIC OK
[127/195] FRAME VERSION OK
[128/195] FRAME COUNT OK
[129/195] FRAME FILE OK
[130/195] THRESHOLD OK
[131/195] NO HITS OK
[132/195] MAX SUM OK
[133/195] REF DELIVERY OK
[134/195] REF CONFIG OK
[135/195] REFERENCE APP OK
[136/195] MEMORY QUERY OK
[137/195] DIRECT TOTAL OK
[138/195] DIRECT FREE OK
[139/195] LARGEST RANGE OK
[140/195] RANGE COUNT OK
[141/195] MEMORY ABI OK
[142/195] REPORT SIZE OK
[143/195] REPORT SHORT OK
[144/195] REPORT PREFIX OK
[145/195] REPORT SHM OK
[146/195] REPORT VIEWS OK
[147/195] REPORT RANGES OK
[148/195] REPORT COMMITTED OK
[149/195] REPORT NUL OK
[150/195] REPORT BOUNDS OK
[151/195] CREATE DIR OK
[152/195] DUPLICATE DIR OK
[153/195] CREATE FILE OK
[154/195] EXCLUSIVE FILE OK
[155/195] REOPEN FILE OK
[156/195] PERSIST BINARY OK
[157/195] PERSIST SEEK OK
[158/195] PERSIST APPEND OK
[159/195] PERSIST RESIZE OK
[160/195] RENAME FILE OK
[161/195] REMOVE FILE OK
[162/195] MISSING FILE OK
[163/195] NONEMPTY DIR OK
[164/195] RENAME DIR OK
[165/195] REMOVE DIR OK
[166/195] LOCK WRITE OK
[167/195] LOCK BUSY OK
[168/195] LOCK RELEASE OK
[169/195] SHARED READ OK
[170/195] WRITER BUSY OK
[171/195] WRITER EXCLUSIVE OK
[172/195] PERMIT LIMIT OK
[173/195] PERMIT RELEASE OK
[174/195] COND TIMEOUT OK
[175/195] COND SIGNAL OK
[176/195] BARRIER ARRIVE OK
[177/195] BARRIER READY OK
[178/195] ONCE INIT OK
[179/195] ONCE REENTRY OK
[180/195] SYNC WORKER OK
[181/195] BUILD PROFILE OK
[182/195] DIRECT CAPABILITY OK
[183/195] FLEX CONFIGURED OK
[184/195] FLEX AVAILABLE OK
[185/195] FLEX CONSISTENCY OK
[186/195] FLEX MAP OK
[187/195] FLEX UNMAP OK
[188/195] FLEX ALIGNMENT OK
[189/195] FLEX GROW OK
[190/195] FLEX REUSE OK
[191/195] FLEX INTEGRITY OK
[192/195] FLEX CONCURRENT OK
[193/195] CAPABILITY POLICY OK
[194/195] MEMORY DIAGNOSTIC OK
[195/195] CAPABILITY REPORT OK
TOTAL 195 | OK 195 | FALHAS 0 | PULADAS 0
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
{ sed -n '181,195p' expected.txt; echo 'LOTE 15 | OK 15 | FALHAS 0 | PULADAS 0'; } | diff -u - <(normalize < /out/quick.txt)

# Each process starts with fresh static state and independent scheduling.
for ((run=2; run<=runs; run++)); do
    timeout 15 ./suite-host > /out/repeat.txt
    normalize < /out/repeat.txt | diff -u expected.txt -
    record_run "$run" /out/repeat.txt
done

check_failure() {
    local step=$1 failure=$2 message=$3 skip=${4:-0} status=0
    local mode=TOTAL total=195 output="/out/fail-$step.txt"
    local -a opts=()
    if ((step >= 181)); then
        mode=LOTE
        total=15
        opts=(QUICK=1)
    fi
    env "${opts[@]}" "$failure" timeout 15 ./suite-host > "$output" || status=$?
    test "$status" = "$step"
    {
        for ((i=196-total; i<=195; i++)); do
            if ((i == step)); then
                printf '[%02d/195] %s\n' "$i" "$message"
            elif (( (i > step && i <= step + skip) || (step == 136 && i == 182) )); then
                printf '[%02d/195] PULADA\n' "$i"
            else
                sed -n "${i}p" expected.txt
            fi
        done
        printf '%s %d | OK %d | FALHAS 1 | PULADAS %d | IDs %02d\n' "$mode" "$total" "$((total-1-skip-(step==136)))" "$((skip+(step==136)))" "$step"
    } | diff -u - <(normalize < "$output")
}
for missed in 12 13 17 52 78; do
    check_failure "$missed" "MISS=$missed" 'NOTIFY FAIL'
done
check_failure 9 FAIL_JOIN=1 'THREADS FAIL JOIN' 186
check_failure 162 MISSING_ERROR=denied 'MISSING FAIL'
check_failure 162 MISSING_ERROR=io 'MISSING FAIL'
check_failure 136 FAIL_SIZE=1 'MEMORY FAIL SIZE' 4
check_failure 136 FAIL_MEMORY=1 'MEMORY FAIL QUERY' 4
check_failure 136 ZERO_TOTAL=1 'MEMORY FAIL ZERO TOTAL' 4
check_failure 136 INVALID_MEMORY=1 'MEMORY FAIL INVALID' 4
check_failure 144 INVALID_REPORT=1 'REPORT FAIL PLATFORM' 6
check_failure 159 FAIL_PERSIST=1 'PERSIST FAIL'
check_failure 183 FAIL_FLEX=1 'FLEX FAIL QUERY' 2
check_failure 183 BAD_FLEX=1 'FLEX FAIL QUERY' 2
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
test "$status" = 196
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
test "$(wc -l < /out/multiple.txt)" = 196
test "$(tail -n 1 /out/multiple.txt | normalize)" = 'TOTAL 195 | OK 189 | FALHAS 3 | PULADAS 3 | IDs 14 20 52'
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
