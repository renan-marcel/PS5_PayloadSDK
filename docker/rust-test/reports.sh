#!/usr/bin/env bash
# Capture host reports in the build archive. Each run owns a new directory.
set -euo pipefail
version=$1
revision=$2
mkdir -p /out/reports
case_run() {
    local name=$1 mode=$2 count=$3 pauses=$4 expected=$5
    shift 5
    local rc=0 out=/out/reports/$name
    env SUITE_REPORT=1 SUITE_MODE="$mode" "$@" timeout 15 ./suite-host > "$out.txt" || rc=$?
    test "$rc" = "$expected"
    local id
    id=$(sed -n 's/^.* | REF \([a-zA-Z0-9]\{6\}\)$/\1/p' "$out.txt")
    [[ $id =~ ^[a-zA-Z0-9]{6}$ ]]
    local dir="/user/temp/rust-suite-$id"
    if (( expected == 182 )); then
        grep -Fx 'REPORT FAIL SAVE' "$out.txt"
        test ! -e "$dir"
        return
    fi
    local modes=(detailed grouped silent)
    test ! -e "$dir/pending"
    mv "$dir/report.csv" "$out.csv"
    rmdir "$dir"
    awk -F, -v id="$id" -v revision="$revision" -v version="$version" \
        -v mode="${modes[$mode]}" -v count="$count" -v pause="$pauses" '
        NR == 1 { if (NF != 15 || $1 != "run" || $14 != "summary_delivery") exit 1; next }
        NF != 15 || $1 != id || $2 != version || $3 != revision || $4 != mode ||
        $5 != 180-count+NR-1 || $9 !~ /^[0-9]+$/ || $11 !~ /^[0-9]+$/ ||
        $12 != pause || $13 !~ /^[0-9]+$/ || $14 == "failed" || $15 != count { exit 1 }
        END { if (NR != count+1) exit 1 }' "$out.csv"
}
case_run detailed 0 180 720000 0
case_run grouped 1 180 48000 0
case_run silent 2 180 0 0
case_run quick 1 15 4000 0 QUICK=1
case_run quick-silent 2 15 0 0 QUICK=1
for name in detailed grouped silent; do
    awk -F, 'NR>1 {print $5, $6, $7}' "/out/reports/$name.csv" > "/tmp/$name.ids"
done
diff -u /tmp/detailed.ids /tmp/grouped.ids
diff -u /tmp/detailed.ids /tmp/silent.ids
test "$(wc -l < /out/reports/detailed.txt)" = 181
test "$(wc -l < /out/reports/grouped.txt)" = 13
test "$(wc -l < /out/reports/silent.txt)" = 1
test "$(wc -l < /out/reports/quick.txt)" = 2
test "$(wc -l < /out/reports/quick-silent.txt)" = 1
grep -F '[166-180/180] OK 15 | FALHAS 0 | PULADAS 0' /out/reports/grouped.txt
case_run denied 2 180 0 162 MISSING_ERROR=denied
grep -F '[162/180] MISSING FAIL' /out/reports/denied.txt
grep -F ',162,MISSING FILE OK,failed,sent,' /out/reports/denied.csv
case_run missed 0 180 720000 12 MISS=12
grep -F ',12,DIRECTORY OK,ok,failed,' /out/reports/missed.csv
case_run miss-group 1 180 48000 4 MISS_GROUP=1
case_run miss-summary 2 180 0 4 MISS_RAW_SUMMARY=1
grep -F 'TOTAL 180 | OK 179 | FALHAS 1 | PULADAS 0 | IDs 04' /out/reports/miss-summary.txt
case_run zero 1 180 48000 136 ZERO_TOTAL=1
grep -F 'TOTAL 180 | OK 175 | FALHAS 1 | PULADAS 4 | IDs 136' /out/reports/zero.txt
grep -F '[136/180] MEMORY FAIL ZERO TOTAL' /out/reports/zero.txt
case_run join 1 180 48000 9 FAIL_JOIN=1
grep -F 'TOTAL 180 | OK 8 | FALHAS 1 | PULADAS 171 | IDs 09' /out/reports/join.txt
case_run storage 2 180 0 182 FAIL_SAVE=1
test "$(find /user/temp -mindepth 1 | wc -l)" = 1
test "$(cat /user/temp/rust-sdk-existing)" = preserve
