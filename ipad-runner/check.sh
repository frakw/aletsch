#!/bin/sh
# The runner may read, take a picture and scroll, by dragging too. Fails when its source calls
# anything that presses, types, swipes, or starts or ends another app.
cd "$(dirname "$0")" || exit 1
drag='press(forDuration: 0, thenDragTo:'
if cat Look/*.swift | grep -vF "$drag" | grep -nE '\.(tap|doubleTap|twoFingerTap|tapElement|press|typeText|typeKey|swipe[A-Z][a-z]*|pinch|rotate|adjust|click|hover|open|launch|terminate|perform)[A-Za-z]*\(|XCUIDevice|XCUIRemote'; then
    echo "the runner calls something it must not" >&2
    exit 1
fi
[ "$(cat Look/*.swift | grep -cF "$drag")" = 1 ] || { echo "more than one place drags" >&2; exit 1; }
# The home screen is named only to say where on the screen a drag goes.
if cat Look/*.swift | grep -F 'XCUIApplication(' | grep -vF 'XCUIApplication(bundleIdentifier: "jp.naver.line")' | grep -vF 'let screen = XCUIApplication(bundleIdentifier: "com.apple.springboard")' \
        | grep -vqF 'Shape.four(XCUIApplication(bundleIdentifier: "com.apple.springboard").frame)' \
    || cat Look/*.swift | grep -E 'screen\.' | grep -vqF 'screen.coordinate('; then
    echo "another app than LINE is named" >&2
    exit 1
fi
echo "the runner only reads, takes a picture and scrolls"
