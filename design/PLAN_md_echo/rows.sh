#!/usr/bin/env bash
# Plan rows p1-p10 of design/PLAN_md_echo.md: the R2/R3 texts of design/SPEC_v0_15_cli.md that no spec
# row (design/SPEC_md_echo/red.sh) and no test of the builder input pins. Usage:
#   bash design/PLAN_md_echo/rows.sh <md-binary> <scratch-dir>
# Prints, per row: "## <id> rc=<exit code> stdout=<bytes>" then the row's stderr verbatim. The plan gate
# (scripts/plan-md-echo-gate.sh prows) diffs this output with design/PLAN_md_echo/expected.txt.
# Author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-12-08.
set -u
MD=$(realpath "$1")
D=$(realpath -m "$2")
mkdir -p "$D"
T='wsh(pk(@0/<0;1>/*))'
C=md1pqztvyyy4qqxpzsdllwl0fk9k6rx # md encode 'wsh(pk(@0/<0;1>/*))' --path bip48

# row <id> <t.txt content or -> <args...>: runs md in a fresh directory $D/<id>; when the content is not
# "-", it is written to t.txt there first (printf %b, so \n works); stdin is /dev/null.
row() {
  local id=$1 content=$2; shift 2
  local w="$D/$id"
  mkdir -p "$w"
  [ "$content" = - ] || printf '%b' "$content" > "$w/t.txt"
  : > "$w/notdir"
  (cd "$w" && env -u DISPLAY -u WAYLAND_DISPLAY "$MD" "$@" < /dev/null > "$w/.stdout" 2> "$w/.stderr")
  local rc=$?
  echo "## $id rc=$rc stdout=$(wc -c < "$w/.stdout" | tr -d ' ')"
  cat "$w/.stderr"
}

row p1 - vectors --out notdir/x
row p2 - gen-man --out notdir/x
row p3 '' encode --in t.txt
row p4 '# only a comment\n' decompose --in t.txt
row p5 '' decode --in t.txt
row p6 '' descriptor "$C" --from-mk1-file t.txt
row p7 - descriptor "$C" --from-mk1-file nofile.txt
row p8 - encode "$T" --separator hyphen
row p9 - encode "$T" --separator zqhunter2
row p10 '\n  \n' encode --in t.txt
