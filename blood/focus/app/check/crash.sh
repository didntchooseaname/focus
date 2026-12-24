#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
ulimit -c 0
report=$FOCUS_DATA_DIR/crash.log
running() { [ "$(find "$FOCUS_DATA_DIR" -name 'running-*.log' | wc -l)" = "$1" ]; }
ended() { kill -s "$1" "$app"; wait "$app" 2> /dev/null || true; }

start "$vault"
holds "a run writes in one file" running 1
ended TERM
start "$vault"
holds "a run that was stopped is no news" test ! -e "$report"
holds "and what it left is gone" running 1
ended SEGV
holds "nothing of it is on the error output" test ! -s "$run/out"
start "$vault"
look crash-told
says "the report has the fault" '^blood crash: SIGSEGV' "$report"
says "and the version" '^Focus [0-9.]*, started 20' "$report"
says "and the calls" '^  #1 ' "$report"
holds "for its owner only" test "$(stat -c %a "$report")" = 600
holds "no note is named in it" bash -c "! grep -q 'Alpha\|Accueil\|$vault' '$report'"
close
holds "a run that ends well leaves nothing" running 0
start "$vault"
look crash-told-once
end
