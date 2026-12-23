#!/usr/bin/env bash
set -euo pipefail
native=/vk/tooling/native
tool=/vk/build/runtime-shim/ps5-native-tool
libs=/opt/sdk/target/lib

# Link, convert, sign and package one title: id, param.json, then link inputs.
package() {
    local id=$1 param=$2
    shift 2
    local app=/out/$id
    mkdir -p "$app/sce_sys" "$app/sce_module"
    grep -Fq "\"titleId\": \"$id\"" "$param"
    prospero-lld -pie -T "$native/ps5-pie.ld" -z max-page-size=0x4000 --gc-sections --eh-frame-hdr \
        --version-script "$native/app-symbols.map" --exclude-libs=ALL \
        -e _start -o "/tmp/$id.elf" /tmp/crt.o "$@" "$libs/libps5platform.a" \
        --as-needed "$libs"/*.so "$libs/libc.a"
    "$tool" link --in "/tmp/$id.elf" --out /tmp/eboot.elf --stub-dir "$libs" \
        --module-sdk 0x02000009 --companion-sdk 0x08050001 --file-name eboot.elf
    "$tool" self --sign --in /tmp/eboot.elf --out "$app/eboot.bin" --magic 0x1D3D154F
    "$tool" self --inspect --file "$app/eboot.bin" >/dev/null
    cp "$param" "$app/sce_sys/param.json"
    # ShadowMountPlus does not register a title without its icon.
    cp suite/native/icon0.png "$app/sce_sys/"
    cp /vk/runtime/libc.prx "$app/sce_module/"
    (cd "$app/sce_module" && sha256sum --check /vk/runtime/libc.prx.sha256)
    llvm-nm -D "/tmp/$id.elf" | grep ' U ' > "/out/$id.imports.txt"
    for symbol in sceKernelGetDirectMemorySize sceKernelConfiguredFlexibleMemorySize sceKernelAvailableFlexibleMemorySize; do
        grep -w "$symbol" "/out/$id.imports.txt"
    done
    (cd "$app" && sha256sum eboot.bin sce_module/libc.prx sce_sys/param.json sce_sys/icon0.png > "/out/$id.sha256")
}

prospero-clang++ -std=c++20 -O2 -fPIC -fno-exceptions -fno-rtti -c "$native/app_crt.cpp" -o /tmp/crt.o
for file in probe/main suite/directory suite/sync suite/interop; do
    prospero-clang -O2 -fPIC -DSUITE -DSUITE_NATIVE -DSUITE_MODE=1 -DQUICK=0 -c "$file.c" -o "/tmp/${file##*/}.o"
done
package PPSA99516 suite/native/param.json --wrap=pthread_join /tmp/{main,directory,sync,interop}.o \
    target/x86_64-unknown-freebsd/release/libsuite.a

prospero-clang -O2 -fPIC -Wall -Wextra -Werror -DSDK_REVISION="\"$1\"" \
    -c suite/native/memory-probe/main.c -o /tmp/memory.o
package PPSA99518 suite/native/memory-probe/param.json /tmp/memory.o
