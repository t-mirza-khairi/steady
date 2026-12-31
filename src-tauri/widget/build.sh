#!/bin/sh
# Adds the desktop widget to the built Steady.app given as $1, then signs both. Needs Xcode.
set -eu
here=$(dirname "$0")
contents="$1/Contents"
appex="$contents/PlugIns/SteadyWidget.appex"
target="$(uname -m)-apple-macos14.0"
mkdir -p "$appex/Contents/MacOS"
cp "$here/Info.plist" "$appex/Contents/Info.plist"
xcrun swiftc -O -target "$target" -parse-as-library -application-extension -Xlinker -e -Xlinker _NSExtensionMain \
  -o "$appex/Contents/MacOS/SteadyWidget" "$here/SteadyWidget.swift"
# Inside out, because each signature covers what it contains. macOS only loads a widget that is sandboxed.
codesign --force --sign - --entitlements "$here/widget.entitlements" "$appex"
codesign --force --sign - "$1"
