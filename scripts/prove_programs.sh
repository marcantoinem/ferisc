#!/usr/bin/env bash
# The timing proof of every library program on the chip (formal/program.sv):
# writes each program's header, then runs formal/program.sby on each, in
# parallel. Needs rtl/sv/ferisc.sv (make tt-sources), sby and bitwuzla (the sim
# shell). Prints one line a program and exits 1 if any proof fails.
#   scripts/prove_programs.sh [name ...]     (default: all)
# HEADERS=dir uses headers already written there (scripts/mutate_programs.sh).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
work=${WORK:-$root/build/formal-programs}
jobs=${JOBS:-$(nproc)}
tasks=${TASKS:-prove cover}
headers=${HEADERS:-$work/headers}
if [ -z "${HEADERS:-}" ]; then
    mkdir -p "$headers"
    cargo run -q -p ferisc --example formal_programs -- "$headers" 2>/dev/null
fi
if [ $# -gt 0 ]; then names=("$@"); else mapfile -t names < "$headers/list.txt"; fi

one() {
    local name=$1 dir=$work/$1
    rm -rf "$dir" && mkdir -p "$dir"
    sed -e "s|^\.\./rtl/sv/|$root/rtl/sv/|" -e "s|^program.sv\$|$root/formal/program.sv|" \
        -e "s|^program.vh\$|program.vh $headers/$name.vh|" "$root/formal/program.sby" > "$dir/program.sby"
    local start=$SECONDS verdict=PASS failed=()
    for task in $tasks; do
        (cd "$dir" && sby -f program.sby "$task" > "$task.log" 2>&1) || failed+=("$task")
    done
    [ ${#failed[@]} -eq 0 ] || verdict="FAIL (${failed[*]})"
    printf '%-24s %-12s %3ds\n' "$name" "$verdict" $((SECONDS - start))
}
export -f one
export root work tasks headers
printf '%s\n' "${names[@]}" | xargs -P "$jobs" -I{} bash -c 'one {}' | tee "$work/results.txt"
total=$(wc -l < "$work/results.txt")
failed=$(grep -c FAIL "$work/results.txt" || true)
echo "$((total - failed)) of $total programs proved"
[ "$failed" -eq 0 ]
