#!/bin/bash
# oton's tests (Swift). With only the Command Line Tools, `swift test` doesn't find the Swift Testing
# macro plugin on its own, and incremental test builds lose it: always from scratch.
set -euo pipefail
cd "$(dirname "$0")/../oton"
ARGS=()
PLUGINS=/Library/Developer/CommandLineTools/usr/lib/swift/host/plugins/testing
if [[ "$(xcode-select -p)" == /Library/Developer/CommandLineTools* && -d "$PLUGINS" ]]; then
  ARGS=(-Xswiftc -plugin-path -Xswiftc "$PLUGINS")
fi
rm -rf .build/test
swift test --scratch-path .build/test "${ARGS[@]}"
