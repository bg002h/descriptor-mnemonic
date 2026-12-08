#!/usr/bin/env bash
# Gate for design/PLAN_md_echo.md (the build plan of design/SPEC_v0_15_cli.md R1-R10, "md echo").
# Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-08.
# Usage: bash scripts/plan-md-echo-gate.sh <stage>   (from inside the repo; $HOME/.cargo/bin first in PATH;
#   --locked everywhere; run it through `build-at-const-path` when the brief says so). Stages:
#     patch    the builder input (PATCH=<path>, default the coordinator's md-echo-proto-r4.patch) has sha256
#              acb0bd572ba6ac1bdef4c23f63761b900fc660cc0be74b670302f23c444d0f63.
#     map      design/PLAN_md_echo/coverage.tsv: every quote occurs in design/SPEC_v0_15_cli.md; every row
#              token is a spec row id (a1..g1, listed in design/SPEC_md_echo/expected.txt), a plan row
#              (p1..p10, listed in design/PLAN_md_echo/expected.txt), a name that occurs in
#              design/PLAN_md_echo.md, or `owner:<text>`; every spec row id and every plan row id is used.
#     tests    the exact test rows (R7 unit rows in no_echo.rs, integration rows in tests/no_argv_echo.rs),
#              each run once with nextest: exactly 9 unit and 4 integration tests ran, all passed; then the
#              8 changed test files (bh1119_md_out_names_input, bh1119_md_out_writes, cc1205_md_render_seat,
#              cli_channels, cli_compose_preset, cli_compose_scheme_alias, cmd_decompose, r3_verify_against):
#              at least one test ran in each, none failed.
#     prows    build md (or MD=<binary>) and diff design/PLAN_md_echo/rows.sh with its expected.txt
#              (rows p1-p10).
#     docs     ci/docs-only.test.sh, ci/code-docs-check.test.sh and ci/code-docs-check.sh.
#     spec     scripts/spec-md-echo-gate.sh all (build, rows a1-g1, scan, the repo CI set).
#     mutant   build a copy of the tree whose `shown` returns its text unchanged (NOSCRUB_MD=<binary>
#              skips the build) and run the spec rows on it: exits 0 only when the rows DIFFER from
#              expected.txt in at least 10 rows (the gate shows it can fail).
#     all      patch, map, tests, prows, docs, spec, mutant, in that order; prints each stage's name and result.
#   No stage or an unknown stage: usage on stderr, exit 2. Otherwise exit 0 only if every stage run passed,
#   else exit 1 after naming the failed stages.
# Does NOT cover: the toolkit manual lockstep (a separate tk change; its own gate is `make -C docs/manual
#   anchor-check` plus markdownlint-cli2), the WORDING_REVIEW rows, the scrub's false-hide and false-keep
#   counts and the leak probe (review runs probe.py, analyze2.py, leakprobe.py), the per-test mutants of the
#   spec's unit rows (the architect ran them; only the no-scrub mutant is re-run here), non-Linux legs,
#   the vendor-freshness gate, and the RED state of the unit tests in no_echo.rs (the module is new, so on
#   base they do not compile; their RED is the no-such-module state, the rows' RED is shown by `spec`).
set -u
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=6
cd "$(git rev-parse --show-toplevel)" || exit 2
failed=()
step() { local name=$1; shift; echo "=== $name"; if "$@"; then echo "PASS: $name"; else echo "FAILED: $name"; failed+=("$name"); fi; }

PATCH_SHA=acb0bd572ba6ac1bdef4c23f63761b900fc660cc0be74b670302f23c444d0f63
PATCH=${PATCH:-/scratch/code/shibboleth/refugium-coordinator/coordinator/agent-reports/architect-md-keysplit-1208/md-echo-proto-r4.patch}
SPEC=design/SPEC_v0_15_cli.md
PLAN=design/PLAN_md_echo.md
COV=design/PLAN_md_echo/coverage.tsv

patch() {
  local got
  got=$(sha256sum "$PATCH" 2>/dev/null | cut -d' ' -f1)
  [ "$got" = "$PATCH_SHA" ] || { echo "patch sha256 is '$got', expected $PATCH_SHA"; return 1; }
}

map() {
  local bad=0 q sec rows t ids used n=0
  ids=$( { grep -E '^## ' design/SPEC_md_echo/expected.txt; grep -E '^## ' design/PLAN_md_echo/expected.txt; } | awk '{print $2}')
  used=""
  while IFS=$'\t' read -r q sec rows; do
    n=$((n+1))
    if [ -z "$q" ] || [ -z "$rows" ]; then echo "line $n: empty quote or rows"; bad=1; continue; fi
    if ! grep -qF -- "$q" "$SPEC"; then echo "line $n: quote not in the spec: $q"; bad=1; fi
    case $rows in owner:*) continue ;; esac
    IFS=',' read -ra toks <<< "$rows"
    for t in "${toks[@]}"; do
      case $t in
        owner:*) ;;
        *) if printf '%s\n' "$ids" | grep -qxF -- "$t"; then used="$used $t"
           elif grep -qF -- "$t" "$PLAN"; then used="$used $t"
           else echo "line $n: row '$t' is no row id and is not in the plan"; bad=1; fi ;;
      esac
    done
  done < "$COV"
  for t in $ids; do
    case " $used " in *" $t "*) ;; *) echo "row $t is in no coverage line"; bad=1 ;; esac
  done
  echo "coverage lines: $n"
  return $bad
}

# run_count <label> <expected count> <nextest args...>: runs nextest once and checks "N tests run: N passed".
run_count() {
  local label=$1 want=$2 out; shift 2
  out=$(cargo nextest run --locked --no-fail-fast --build-jobs 6 -j 6 -p md-cli "$@" 2>&1); local rc=$?
  echo "$out" | grep -E 'Summary|error: no tests' | sed "s/^/$label: /"
  [ $rc -eq 0 ] || { echo "$out" | grep -E '^\s+FAIL' | head -20; echo "$label: nextest exit $rc"; return 1; }
  echo "$out" | grep -qE "Summary.* $want tests run: $want passed" || { echo "$label: expected exactly $want tests run and passed"; return 1; }
}

tests() {
  local r=0 f
  run_count 'unit rows (no_echo::tests)' 9 -E 'test(no_echo::tests::)' || r=1
  run_count 'integration rows (no_argv_echo)' 4 -E 'binary(no_argv_echo)' || r=1
  for f in bh1119_md_out_names_input bh1119_md_out_writes cc1205_md_render_seat cli_channels \
           cli_compose_preset cli_compose_scheme_alias cmd_decompose r3_verify_against; do
    out=$(cargo nextest run --locked --no-fail-fast --build-jobs 6 -j 6 -p md-cli -E "binary($f)" 2>&1); rc=$?
    echo "$out" | grep -E 'Summary' | sed "s/^/$f: /"
    if [ $rc -ne 0 ]; then echo "$out" | grep -E '^\s+FAIL' | head -5; r=1; fi
    echo "$out" | grep -qE 'Summary.* [1-9][0-9]* tests run' || { echo "$f: no test ran"; r=1; }
  done
  return $r
}

if [ -n "${MD:-}" ]; then
  build() { echo "using MD=$MD"; }
else
  MD="target/debug/md"
  build() { cargo build --locked -p md-cli --bin md; }
fi

prows() {
  local D rc
  D=$(mktemp -d)
  bash design/PLAN_md_echo/rows.sh "$MD" "$D/rows" > "$D/actual.txt" 2>&1
  diff -u design/PLAN_md_echo/expected.txt "$D/actual.txt"
  rc=$?
  rm -r "$D"
  return $rc
}

docs() {
  local r=0
  bash ci/docs-only.test.sh || r=1
  bash ci/code-docs-check.test.sh || r=1
  bash ci/code-docs-check.sh || r=1
  return $r
}

spec() { bash scripts/spec-md-echo-gate.sh all; }

mutant() {
  local D m
  D=$(mktemp -d "${TMPDIR:-/tmp}/md-noscrub.XXXXXX") || return 1
  if [ -n "${NOSCRUB_MD:-}" ]; then
    m=$NOSCRUB_MD
  else
    rsync -a --exclude target --exclude .git ./ "$D/src/" || return 1
    sed -i '/^pub(crate) fn shown/,/^}/ s/^    scrub(msg, &argv)$/    let _ = \&argv; msg.to_string()/' "$D/src/crates/md-cli/src/no_echo.rs"
    grep -q 'msg.to_string()' "$D/src/crates/md-cli/src/no_echo.rs" || { echo "mutation did not apply"; return 1; }
    (cd "$D/src" && cargo build --locked -p md-cli --bin md) || return 1
    m=$D/src/target/debug/md
  fi
  bash design/SPEC_md_echo/red.sh "$m" "$D/rows" > "$D/actual.txt" 2>&1
  diff design/SPEC_md_echo/expected.txt "$D/actual.txt" > /dev/null && { echo "no-scrub build passed every row: the rows cannot fail"; return 1; }
  local rowsdiff
  rowsdiff=$(diff <(awk '/^## /{id=$2} {print id"\t"$0}' design/SPEC_md_echo/expected.txt) <(awk '/^## /{id=$2} {print id"\t"$0}' "$D/actual.txt") | grep '^[<>]' | cut -f1 | sed 's/^[<>] //' | sort -u | wc -l)
  echo "distinct rows that differ: $rowsdiff"
  [ "$rowsdiff" -ge 10 ] || { echo "fewer than 10 rows differ"; return 1; }
}

usage() { echo "usage: bash scripts/plan-md-echo-gate.sh patch|map|tests|prows|docs|spec|mutant|all" >&2; exit 2; }
[ $# -eq 1 ] || usage
case $1 in
  patch) step patch patch ;;
  map) step map map ;;
  tests) step build build; step tests tests ;;
  prows) step build build; step prows prows ;;
  docs) step docs docs ;;
  spec) step spec spec ;;
  mutant) step mutant mutant ;;
  all) step patch patch; step map map; step build build; step tests tests; step prows prows; step docs docs; step spec spec; step mutant mutant ;;
  *) usage ;;
esac
if [ ${#failed[@]} -gt 0 ]; then echo "FAILED stages: ${failed[*]}"; exit 1; fi
echo "ALL PASSED: $1"
