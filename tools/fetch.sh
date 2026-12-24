#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../blood"
blood pkg fetch --offline > /dev/null 2>&1 || blood pkg fetch
