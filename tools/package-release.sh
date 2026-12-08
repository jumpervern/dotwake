#!/bin/sh
# Stage a prebuilt native executable with its skill; zip and unzip are release tools only.
set -eu
if [ "$#" -ne 3 ]; then echo 'usage: tools/package-release.sh BINARY PLATFORM OUTPUT_DIR' >&2; exit 2; fi
repo=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
binary=$1
case $2 in macos-arm64|macos-x64|linux-x64|linux-arm64) name=dotwake;; windows-x64) name=dotwake.exe;; *) echo 'unknown platform' >&2; exit 2;; esac
mkdir -p "$3"; dest=$(CDPATH='' cd -- "$3" && pwd)
version=$(sed -n 's/^version = "\([^"]*\)"$/\1/p' "$repo/Cargo.toml" | head -1)
archive="$dest/dotwake-v$version-$2.zip"; [ ! -e "$archive" ] || { echo "archive already exists" >&2; exit 1; }
stage=$(mktemp -d); trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/dotwake/bin"; cp -R "$repo/skills/dotwake/SKILL.md" "$repo/skills/dotwake/references" "$repo/skills/dotwake/agents" "$stage/dotwake/"
cp "$repo/docs/THIRD-PARTY.txt" "$stage/dotwake/"; cp "$binary" "$stage/dotwake/bin/$name"; chmod 755 "$stage/dotwake/bin/$name"
(cd "$stage" && zip -q -X -r "$archive" dotwake)
