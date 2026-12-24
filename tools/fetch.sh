#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../blood"
blood pkg fetch --offline > /dev/null 2>&1 && exit
for pause in 5 20 60; do
    blood pkg fetch && exit
    echo "the packages of Blood did not come: once more in $pause s" >&2
    sleep "$pause"
done
blood pkg fetch
