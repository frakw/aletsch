#!/bin/sh
# Runs the first look on a connected iPad and brings the masked shape and the picture back.
# Usage: IPAD=<device id> TEAM=<signing team id> run.sh <empty folder outside the repository>
# TEST=testWhole MINUTES=20 reads the open chat back to its beginning instead, words and all.
#
# It signs with the account already set up in Xcode. The first time, Xcode may have to register
# the iPad and make a profile there: that needs ALLOW_PROVISIONING=1, given on purpose.
# The picture shows the chat as it is: it stays in the folder given.
set -e
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?an empty folder outside the repository}
"$here/check.sh"
[ -n "$ALLOW_PROVISIONING" ] && allow="-allowProvisioningUpdates -allowProvisioningDeviceRegistration"
mkdir -p "$out"
export TEST_RUNNER_LOOK_MINUTES="${MINUTES:-3}"
xcodebuild test -quiet -project "$here/Look.xcodeproj" -scheme Look "-only-testing:Look/Look/${TEST:-testLook}" \
    -destination "id=${IPAD:?the id of the iPad}" -derivedDataPath "$out/build" \
    -resultBundlePath "$out/look.xcresult" -collect-test-diagnostics never DEVELOPMENT_TEAM="${TEAM:?the signing team}" $allow
xcrun xcresulttool export attachments --path "$out/look.xcresult" --output-path "$out/look"
echo "in $out/look"
