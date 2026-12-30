#!/bin/sh
# The runner may read, take a picture and scroll. Fails when its source calls anything that
# presses, types, swipes, or starts or ends another app.
cd "$(dirname "$0")" || exit 1
if grep -nE '\.(tap|doubleTap|twoFingerTap|tapElement|press|typeText|typeKey|swipe[A-Z][a-z]*|pinch|rotate|adjust|click|hover|open|launch|terminate|perform)[A-Za-z]*\(|XCUIDevice|XCUIRemote' Look/*.swift; then
    echo "the runner calls something it must not" >&2
    exit 1
fi
[ "$(grep -c 'XCUIApplication(' Look/*.swift)" = 1 ] || { echo "more than one app is named" >&2; exit 1; }
echo "the runner only reads, takes a picture and scrolls"
