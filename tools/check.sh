#!/usr/bin/env bash
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
export LC_ALL=C.UTF-8
export BLOOD_JOBS=${FOCUS_CHECK_JOBS:-3}
scope=${FOCUS_CHECK_PATH:-.}
log=${FOCUS_CHECK_LOG:-$root/target/check}
mkdir -p "$log"
failed=0
wanted=("$@")

want() {
    [ ${#wanted[@]} -eq 0 ] && return 0
    local w
    for w in "${wanted[@]}"; do [ "$w" = "$1" ] && return 0; done
    return 1
}

step() {
    want "$1" || return 0
    if "${@:2}" > "$log/$1.txt" 2>&1; then
        echo "ok    $1"
    else
        echo "FAIL  $1 (full output: target/check/$1.txt)"
        head -n 12 "$log/$1.txt" | cut -c1-160
        failed=1
        [ -z "${FOCUS_CHECK_ALL:-}" ] && exit 1
    fi
    return 0
}

allowed() { grep -v '^#' "$1" | grep -v '^$'; }

check_chars() {
    local hits
    hits=$(git ls-files 'blood/focus/*.blood' 'blood/tools/*' 'locales/*.ftl' 'tools/*.sh' 'tools/*.focus' 'blood/*.md' README.md |
        grep -vE '_tests\.blood$|/fixtures/|/data/|^blood/pkg/' |
        tr '\n' '\0' |
        xargs -0 -r grep -nHP '[\x{2014}\x{2013}\x{2190}-\x{21FF}\x{27F5}-\x{27FF}\x{2900}-\x{297F}\x{1F300}-\x{1FAFF}\x{2600}-\x{26FF}\x{2700}-\x{27BF}]' |
        grep -vEf <(allowed tools/check-chars-allowed.txt))
    [ -z "$hits" ] && return 0
    echo "$hits"
    return 1
}

check_french() {
    local hits
    hits=$(git ls-files 'blood/focus/*.blood' |
        grep -vE '_tests\.blood$|/fixtures/|/data/|^blood/focus/i18n/embedded/|/tool/' |
        tr '\n' '\0' |
        xargs -0 -r grep -nHP '[àâçéèêëîïôùûüÿœÀÂÇÉÈÊÎÔÙÛ]' |
        grep -vEf <(allowed tools/check-french-allowed.txt))
    [ -z "$hits" ] && return 0
    echo "$hits"
    return 1
}

check_versions() {
    local version hits
    tools/release.py version || return 1
    version=$(sed -n 's/^ *toolchain: "\(.*\)"$/\1/p' blood/workspace.blood)
    [ -n "$version" ] || { echo "blood/workspace.blood names no toolchain"; return 1; }
    hits=$(grep -nHE '(^|[^0-9.])0\.0\.[0-9]' .github/workflows/*.yml .github/actions/*/action.yml nix/*.nix README.md NOTICE | grep -vF "$version")
    [ -z "$hits" ] && return 0
    echo "Blood is $version in blood/workspace.blood, and not here:"
    echo "$hits"
    return 1
}

blood_at() { (cd blood && blood "$1" "$scope"); }

packages_of_part() {
    local folder
    git ls-files 'blood/*package.blood' | sed 's|^blood/||; s|/package\.blood$||' | grep -v /fixtures/ | while read -r folder; do
        echo "$folder $(cd blood && git ls-files "$folder/*.blood" | xargs grep -hc '^ *test "' | awk '{ sum += $1 } END { print sum + 0 }')"
    done | awk -v part="${1%/*}" -v parts="${1#*/}" '
        { split($1, at, "/"); unit = at[1] "/" at[2]; if ($1 == unit || !(unit in weight)) weight[unit] = $2; held[unit] = held[unit] " " $1 }
        END {
            while (length(weight) > 0) {
                heaviest = ""
                for (unit in weight) if (heaviest == "" || weight[unit] > weight[heaviest] || (weight[unit] == weight[heaviest] && unit < heaviest)) heaviest = unit
                lightest = 1
                for (i = 2; i <= parts; i++) if (load[i] < load[lightest]) lightest = i
                load[lightest] += weight[heaviest] + 1
                if (lightest == part) printf "%s", held[heaviest]
                delete weight[heaviest]
            }
        }'
}

tests() {
    [ -n "${FOCUS_CHECK_PART:-}" ] || { blood_at test; return; }
    local packages
    read -r -a packages <<< "$(packages_of_part "$FOCUS_CHECK_PART")"
    echo "${#packages[@]} packages: ${packages[*]}"
    [ ${#packages[@]} -gt 0 ] && (cd blood && blood test "${packages[@]}")
}

windows() {
    local program failed=0
    for program in focus/app focus/mcp; do
        (cd blood && blood build "$program" --target x86_64-pc-windows-msvc --emit ir -o "$log/windows") || failed=1
        rm -rf "$log/windows"
    done
    return $failed
}

build() { if [ "$scope" = . ]; then tools/build.sh; else blood_at build; fi; }

uses_blood() {
    local s
    for s in check lint windows test build; do want "$s" && return 0; done
    return 1
}
if uses_blood && ! tools/fetch.sh > "$log/fetch.txt" 2>&1; then
    echo "FAIL  the packages of Blood (tools/fetch.sh)"
    head -n 12 "$log/fetch.txt" | cut -c1-160
    exit 1
fi

step chars check_chars
step french check_french
step versions check_versions
step rules python3 tools/blood_rules.py ${FOCUS_CHECK_PATH:-}
step check blood_at check
step lint blood_at lint
step windows windows
step test tests
step build build
exit $failed
