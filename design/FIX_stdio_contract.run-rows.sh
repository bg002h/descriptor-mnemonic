#!/bin/bash
# run-rows.sh ROWS BIN_DIR OUT
# ROWS: one row per line, "ID<TAB>command". Each command runs under bash -c in a fresh empty dir with the
# repo's debug binaries first on PATH, so a row names a binary by its bare name (`md`), exactly as
# the FIX doc prints it. Prints per row: the command, exit code, stdout and stderr (each capped at 12 lines).
# A row that needs a terminal makes one itself with script(1) (util-linux) under timeout; the runner gives none.
# Every row's stdin is /dev/null and the rows file is read on fd 3: on fd 0 (the ms runner's form) two rows after
# a pty row went missing in a measured run (2026-12-09). Does not cover: timing under heavy load (pty rows sleep 1-4 s).
rows=$1 bindir=$2 out=$3
unset -f $(compgen -A function)  # an exported function named like the binary would shadow it
: > "$out"
while IFS=$'\t' read -r -u 3 id cmd; do
  [ -z "$id" ] && continue
  case "$id" in \#*) continue ;; esac
  mkdir -p "${ROWTMP:-/scratch/cache/tmp/run-rows}" && d=$(mktemp -d "${ROWTMP:-/scratch/cache/tmp/run-rows}/row.XXXXXX") || exit 2
  ( cd "$d" && PATH="$bindir:$PATH" env -u DISPLAY -u WAYLAND_DISPLAY -u BASH_ENV SHELL=/bin/bash bash -c "$cmd" >"$d.out" 2>"$d.err"; echo $? >"$d.rc" ) </dev/null
  {
    echo "### $id"
    echo "\$ $cmd"
    echo "exit=$(cat "$d.rc")"
    echo "--- stdout"; head -12 "$d.out"
    echo "--- stderr"; head -12 "$d.err"
  } >>"$out"
  rm -r -- "$d" "$d.out" "$d.err" "$d.rc"
done 3<"$rows"
