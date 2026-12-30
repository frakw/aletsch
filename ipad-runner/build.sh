#!/bin/sh
# Compiles the runner for any iPad, unsigned: shows that it builds, cannot be installed.
# Usage: build.sh <folder for what is built>
set -e
here=$(cd "$(dirname "$0")" && pwd)
"$here/check.sh"
xcodebuild build-for-testing -quiet -project "$here/Look.xcodeproj" -scheme Look \
    -destination 'generic/platform=iOS' -derivedDataPath "${1:?a folder for what is built}" \
    CODE_SIGNING_ALLOWED=NO COMPILER_INDEX_STORE_ENABLE=NO
