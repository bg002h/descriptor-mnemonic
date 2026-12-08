#!/usr/bin/env bash
# Gate for design/SPEC_v0_15_cli.md "No argument or file text in an error" (MDE-W1..W5,
# md-file-content-echo). Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-08.
# Usage: bash scripts/spec-md-echo-gate.sh <stage>   (run from inside the repo; $HOME/.cargo/bin first in
#   PATH; --locked everywhere; CARGO_BUILD_JOBS=6). Stages:
#     rows   build md (or use MD=<path to a binary named md>: clap's Usage line prints the binary's
#            name) and diff design/SPEC_md_echo/red.sh's output with design/SPEC_md_echo/expected.txt
#            (rows a1-a18, a9b, c1, c2, d1-d7, f1-f10, g1; each row's rc, stdout size and whole stderr),
#            the spec's fixed column.
#     scan   source rules: no MD_SCRUB_TRACE, `argv_len_mark` or env read in crates/md-cli/src/no_echo.rs
#            before its #[cfg(test)]; no file or stdin read (`read_to_string(`, `io::stdin`, `fs::read(`,
#            `File::open(`, `read_to_end(`, `read_line(`, `.read(true)`, an imported `stdin`) in
#            crates/md-cli/src outside no_echo.rs before each file's #[cfg(test)].
#     ci     the repo CI set (ci.yml): nextest all features, doctests, clippy -D warnings, fmt,
#            no-default-features build, rustdoc -D warnings, the grouping and shared-ci shas, the
#            docs-only and code-docs checks.
#     all    every stage above, in that order; prints each stage's name and result.
#   No stage or an unknown stage: usage on stderr, exit 2. Otherwise exit 0 only if every stage run passed,
#   else exit 1 after naming the failed stages.
# Does NOT cover: the toolkit manual lockstep (mnemonic-toolkit docs/manual/src/40-cli-reference/42-md.md;
#   a separate toolkit change), the WORDING_REVIEW rows, the scrub's false-hide and false-keep counts (the
#   spec's probe, run by the review, not here), non-Linux legs, the vendor-freshness gate.
set -u
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=6
cd "$(git rev-parse --show-toplevel)" || exit 2
failed=()
step() { local name=$1; shift; echo "=== $name"; if "$@"; then echo "PASS: $name"; else echo "FAILED: $name"; failed+=("$name"); fi; }

if [ -n "${MD:-}" ]; then
  build() { echo "using MD=$MD"; }
else
  MD="${CARGO_TARGET_DIR:-target}/debug/md"
  build() { cargo build --locked -p md-cli --bin md; }
fi

rows() {
  local D rc
  D=$(mktemp -d -p /scratch/cache)
  bash design/SPEC_md_echo/red.sh "$MD" "$D/rows" > "$D/actual.txt" 2>&1
  diff -u design/SPEC_md_echo/expected.txt "$D/actual.txt"
  rc=$?
  rm -r "$D"
  return $rc
}

# The part of a Rust file before its first #[cfg(test)].
shipped() { awk '/#\[cfg\(test\)\]/{exit} {print}' "$1"; }

scan() {
  local f bad=0 n=crates/md-cli/src/no_echo.rs
  if [ ! -f "$n" ]; then echo "missing $n"; return 1; fi
  if shipped "$n" | grep -nE 'MD_SCRUB_TRACE|argv_len_mark|env::var'; then
    echo "no_echo.rs reads the environment or keeps a trace outside #[cfg(test)]"; bad=1
  fi
  while IFS= read -r f; do
    [ "$f" = "$n" ] && continue
    if shipped "$f" | grep -nE 'read_to_string\(|io::stdin\(\)|fs::read\(|File::open\(|read_to_end\(|read_line\(|\.read\(true\)|io::\{[^}]*\bstdin\b|io::stdin\b' | sed "s|^|$f:|" | grep .; then bad=1; fi
  done < <(find crates/md-cli/src -name '*.rs' | sort)
  return $bad
}

ci() {
  local r=0
  c() { "$@" || { echo "FAILED command: $*"; r=1; }; }
  c cargo nextest run --locked --workspace --all-targets --all-features --no-fail-fast --build-jobs 6 -j 6
  c cargo test --locked --workspace --doc --all-features
  c cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  c cargo fmt --all --check
  c cargo build --locked -p md-cli --no-default-features
  c env RUSTDOCFLAGS='-D warnings' cargo doc --locked --workspace --no-deps --document-private-items --all-features
  c bash -c 'cd design && sha256sum -c display-grouping-vectors.tsv.sha256'
  c sha256sum --check --strict ci/shared-ci.sha256
  c bash ci/docs-only.test.sh
  c bash ci/code-docs-check.test.sh
  c bash ci/code-docs-check.sh
  return $r
}


usage() { echo "usage: bash scripts/spec-md-echo-gate.sh rows|scan|ci|all" >&2; exit 2; }
[ $# -eq 1 ] || usage
case $1 in
  rows) step build build; step rows rows ;;
  scan) step scan scan ;;
  ci) step ci ci ;;
  all) step build build; step rows rows; step scan scan; step ci ci ;;
  *) usage ;;
esac
if [ ${#failed[@]} -gt 0 ]; then echo "FAILED stages: ${failed[*]}"; exit 1; fi
echo "ALL PASSED: $1"
