#!/bin/sh
# The tests that need no device: the reader's parts against made-up screens. Needs a JDK (17 or
# later), nothing of Android. More made-up chats: CHATS=300 ./test.sh
set -e
cd "$(dirname "$0")"
rm -rf build/test && mkdir -p build/test
JAVAC="java -m jdk.compiler/com.sun.tools.javac.Main"
$JAVAC -nowarn -d build/test \
    src/aletsch/app/Node.java src/aletsch/app/Item.java src/aletsch/app/Piece.java \
    src/aletsch/app/Parse.java src/aletsch/app/Phone.java src/aletsch/app/Strip.java \
    src/aletsch/app/Transcript.java src/aletsch/app/Reader.java $(find test -name '*.java')
java -Dchats="${CHATS:-40}" -cp build/test aletsch.app.SelfTest
