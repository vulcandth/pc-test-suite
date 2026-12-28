#!/usr/bin/env bash
# Keep the current revision of a checkout unless the user specifies a different revision.
# If the revisions differ, stop before the build.
set -euo pipefail
cd "$(dirname "$0")/.."
game=${1:-.local/polishedcrystal}
revision=${2:-8d20fd096ae09a194410e4d2201492b62acdd194}
jobs=${JOBS:-4}

if [[ $# -gt 2 || ! "$revision" =~ ^[0-9a-f]{40}$ ]]; then
    echo "Usage: bash scripts/build-rom.sh [directory [full-commit-id]]" >&2
    exit 1
fi

export PATH="$PWD/.local/rgbds:$PATH"
for tool in git make cc c++ rgbasm rgblink rgbfix rgbgfx; do
    if ! command -v "$tool" >/dev/null; then
        echo "Missing $tool. See the build prerequisites in README.md." >&2
        exit 1
    fi
done
rgbasm -V

if [[ ! -e "$game" ]]; then
    mkdir -p .local
    git init -q -- "$game"
    git -C "$game" remote add origin https://github.com/Rangi42/polishedcrystal.git
    git -C "$game" fetch --depth 1 origin "$revision"
    git -C "$game" checkout --detach FETCH_HEAD
elif [[ ! -f "$game/Makefile" ]]; then
    echo "No Polished Crystal Makefile in $game. Refer to README.md." >&2
    exit 1
elif [[ -n "${2:-}" && "$(git -C "$game" rev-parse HEAD)" != "$revision" ]]; then
    echo "The checkout in $game has a different revision. Select a new directory." >&2
    exit 1
else
    echo "Use the current revision in $game."
fi

cd "$game"
make -j"$jobs" -C tools
case "$(uname -s)" in
    MSYS*|MINGW*|CYGWIN*)
        # The upstream .lzp rule names tools/lzpcompress without its Windows suffix.
        printf 'tools/lzpcompress: tools/lzpcompress.exe ;\n' | make -j"$jobs" -f Makefile -f - crystal
        ;;
    *)
        make -j"$jobs" crystal
        ;;
esac
