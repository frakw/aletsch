#!/bin/sh
# Builds aletsch.apk from what is next to this file, without Android's SDK or Gradle. Needs a
# JDK (17 or later), Python 3 with the `cryptography` package, and the D8 compiler of Android,
# which is `lib/r8.jar` of Android's command line tools or `d8.jar` of its build tools:
#
#     R8_JAR=/path/to/r8.jar ./build.sh
#
# The files under stubs/ are outlines of the classes of Android the app uses, so that it can be
# compiled without Android's SDK; they are not put into the app. The app is signed with a key
# made here on the first build (debug.key, debug.crt): keep it to yourself, and keep it if a
# later build is to be installed over an earlier one.
set -e
cd "$(dirname "$0")"
: "${R8_JAR:?set R8_JAR to the r8.jar or d8.jar of Android}"
rm -rf build && mkdir -p build/stubs build/classes build/dex
JAVAC="java -m jdk.compiler/com.sun.tools.javac.Main"
$JAVAC -nowarn -source 8 -target 8 -d build/stubs $(find stubs -name '*.java') 2>&1 | grep -v '^warning\|^[0-9]* warning' || true
$JAVAC -nowarn -source 8 -target 8 -cp build/stubs -d build/classes $(find src -name '*.java') 2>&1 | grep -v '^warning\|^[0-9]* warning' || true
for source in $(find src -name '*.java'); do
    [ -f "build/classes/$(echo "${source#src/}" | sed 's/java$/class/')" ] || { echo "not compiled: $source"; exit 1; }
done
java -cp "$R8_JAR" com.android.tools.r8.D8 --min-api 26 --no-desugaring --output build/dex \
    $(find build/classes -name '*.class')
[ -f debug.key ] || python3 tools/mkapk.py key debug.key debug.crt
python3 tools/mkapk.py build AndroidManifest.xml res build/dex/classes.dex debug.key debug.crt aletsch.apk
ls -l aletsch.apk
