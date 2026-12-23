#!/usr/bin/env bash
set -euo pipefail
native=/vk/tooling/native
tool=/vk/build/runtime-shim/ps5-native-tool
libs=/opt/sdk/target/lib
app=/out/PPSA99516
mkdir -p "$app/sce_sys" "$app/sce_module"
prospero-clang++ -std=c++20 -O2 -fPIC -fno-exceptions -fno-rtti -c "$native/app_crt.cpp" -o /tmp/crt.o
for file in probe/main suite/directory suite/sync suite/interop; do
    prospero-clang -O2 -fPIC -DSUITE -DSUITE_NATIVE -DSUITE_MODE=1 -DQUICK=0 -c "$file.c" -o "/tmp/${file##*/}.o"
done
prospero-lld -pie -T "$native/ps5-pie.ld" -z max-page-size=0x4000 --gc-sections --eh-frame-hdr \
    --version-script "$native/app-symbols.map" --exclude-libs=ALL --wrap=pthread_join \
    -e _start -o /tmp/title.elf /tmp/{crt,main,directory,sync,interop}.o \
    target/x86_64-unknown-freebsd/release/libsuite.a "$libs/libps5platform.a" \
    --as-needed "$libs"/*.so "$libs/libc.a"
"$tool" link --in /tmp/title.elf --out /tmp/eboot.elf --stub-dir "$libs" \
    --module-sdk 0x02000009 --companion-sdk 0x08050001 --file-name eboot.elf
"$tool" self --sign --in /tmp/eboot.elf --out "$app/eboot.bin" --magic 0x1D3D154F
cp /tree/rust/suite/native/param.json "$app/sce_sys/"
cp /vk/runtime/libc.prx "$app/sce_module/"
"$tool" self --inspect --file "$app/eboot.bin" >/dev/null
(cd "$app/sce_module" && sha256sum --check /vk/runtime/libc.prx.sha256)
llvm-nm -D /tmp/title.elf | grep ' U ' > /out/imports.txt

for symbol in sceKernelGetDirectMemorySize sceKernelConfiguredFlexibleMemorySize sceKernelAvailableFlexibleMemorySize; do
    grep -w "$symbol" /out/imports.txt
done
(cd "$app" && sha256sum eboot.bin sce_module/libc.prx sce_sys/param.json > /out/title.sha256)
