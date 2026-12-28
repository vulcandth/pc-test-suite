#!/usr/bin/env bash
# Build an unmodified game checkout. This helper never changes an existing checkout's ref.
set -euo pipefail
cd "$(dirname "$0")/.."
game=.local/polishedcrystal
revision=8d20fd096ae09a194410e4d2201492b62acdd194
jobs=${JOBS:-4}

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
    git init -q "$game"
    git -C "$game" remote add origin https://github.com/Rangi42/polishedcrystal.git
    git -C "$game" fetch --depth 1 origin "$revision"
    git -C "$game" checkout --detach FETCH_HEAD
elif [[ ! -f "$game/Makefile" ]]; then
    echo "Expected a Polished Crystal checkout in $game. See README.md to use a separate build." >&2
    exit 1
else
    echo "Reusing $game at its current revision."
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
