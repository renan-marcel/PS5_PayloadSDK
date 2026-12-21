#!/usr/bin/env bash
set -euo pipefail
mkdir /tree /out
tar xf /tmp/sdk.tar -C /tree
bash /tree/platform/tools/setup-sdk.sh /opt/sdk "$1"
export PLATFORM_INCLUDE=/tree/platform/include
bash /test/samples/build.sh /out
cd /out
sha256sum *.elf *.so > SHA256SUMS
