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
    local dir="${root:-/user/temp}/rust-suite-$id"
    if (( expected == 197 )); then
        grep -Fx 'REPORT FAIL SAVE' "$out.txt"
        test ! -e "$dir"
        return
    fi
    local modes=(detailed grouped silent)
    test ! -e "$dir/pending"
    test "$(stat -c %a "$dir" "$dir/report.csv" | xargs)" = "755 644"
    mv "$dir/report.csv" "$out.csv"
    rmdir "$dir"
    awk -F, -v id="$id" -v revision="$revision" -v version="$version" \
        -v mode="${modes[$mode]}" -v count="$count" -v pause="$pauses" '
        NR == 1 { if (NF != 16 || $1 != "run" || $14 != "summary_delivery") exit 1; next }
        NF != 16 || $1 != id || $2 != version || $3 != revision || $4 != mode ||
        $5 != 195-count+NR-1 || $9 !~ /^[0-9]+$/ || $11 !~ /^[0-9]+$/ ||
        $12 != pause || $13 !~ /^[0-9]+$/ || $14 == "failed" || $15 != count { exit 1 }
        END { if (NR != count+1) exit 1 }' "$out.csv"
}
case_run detailed 0 195 780000 0
case_run grouped 1 195 52000 0
case_run silent 2 195 0 0
case_run quick 1 15 4000 0 QUICK=1
case_run quick-silent 2 15 0 0 QUICK=1
for name in detailed grouped silent; do
    awk -F, 'NR>1 {print $5, $6, $7}' "/out/reports/$name.csv" > "/tmp/$name.ids"
done
diff -u /tmp/detailed.ids /tmp/grouped.ids
diff -u /tmp/detailed.ids /tmp/silent.ids
test "$(wc -l < /out/reports/detailed.txt)" = 196
test "$(wc -l < /out/reports/grouped.txt)" = 14
test "$(wc -l < /out/reports/silent.txt)" = 1
test "$(wc -l < /out/reports/quick.txt)" = 2
test "$(wc -l < /out/reports/quick-silent.txt)" = 1
grep -F '[181-195/195] OK 15 | FALHAS 0 | PULADAS 0' /out/reports/grouped.txt
case_run denied 2 195 0 162 MISSING_ERROR=denied
grep -F '[162/195] MISSING FAIL' /out/reports/denied.txt
grep -F ',162,MISSING FILE OK,failed,sent,' /out/reports/denied.csv
case_run missed 0 195 780000 12 MISS=12
grep -F ',12,DIRECTORY OK,ok,failed,' /out/reports/missed.csv
case_run miss-group 1 195 52000 4 MISS_GROUP=1
case_run miss-summary 2 195 0 4 MISS_RAW_SUMMARY=1
grep -F 'TOTAL 195 | OK 194 | FALHAS 1 | PULADAS 0 | IDs 04' /out/reports/miss-summary.txt
case_run zero 1 195 52000 136 ZERO_TOTAL=1
grep -F 'TOTAL 195 | OK 189 | FALHAS 1 | PULADAS 5 | IDs 136' /out/reports/zero.txt
grep -F '[136/195] MEMORY FAIL ZERO TOTAL' /out/reports/zero.txt
case_run payload 1 195 52000 0 ZERO_TOTAL=1 SIM_PAYLOAD=1
grep -F 'TOTAL 195 | OK 189 | FALHAS 0 | PULADAS 0 | N/A 6' /out/reports/payload.txt
case_run noflex 1 195 52000 136 ZERO_TOTAL=1 SIM_PAYLOAD=1 FAIL_FLEX=1
case_run join 1 195 52000 9 FAIL_JOIN=1
grep -F 'TOTAL 195 | OK 8 | FALHAS 1 | PULADAS 186 | IDs 09' /out/reports/join.txt
case_run storage 2 195 0 197 FAIL_SAVE=1
case_run quick-payload 1 15 4000 0 QUICK=1 ZERO_TOTAL=1 SIM_PAYLOAD=1
grep -F 'LOTE 15 | OK 14 | FALHAS 0 | PULADAS 0 | N/A 1' /out/reports/quick-payload.txt
# A title has no /user/temp: every step and the report must use /app0 alone.
test ! -e /app0 && test ! -e /download0
mkdir /app0
mv /user/temp /user/hidden
root=/app0 case_run title 1 195 52000 0 SUITE_ROOT=/app0
rmdir /app0
mv /user/hidden /user/temp
test "$(find /user/temp -mindepth 1 | wc -l)" = 1
test "$(cat /user/temp/rust-sdk-existing)" = preserve
