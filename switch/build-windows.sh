#!/usr/bin/env bash
set -euo pipefail

# Run inside the same devkitPro container as build.ps1, after wasm2c.
apt-get update -qq
export DEBIAN_FRONTEND=noninteractive
apt-get install -y -qq gcc-mingw-w64-x86-64-win32

sdk="$PWD/build/windows-sdk"
out="$PWD/dist/windows-x64"
target=x86_64-w64-mingw32
mkdir -p "$sdk" "$out/licenses"
includes=()
libraries=()
for package in 'SDL SDL2 2.32.10' 'SDL_image SDL2_image 2.8.8' 'SDL_ttf SDL2_ttf 2.24.0'; do
    read -r upstream name version <<< "$package"
    directory="$sdk/$name-$version"
    if [[ ! -f "$directory/$target/bin/$name.dll" ]]; then
        archive="$name-devel-$version-mingw.tar.gz"
        curl -fLsS --retry 2 "https://github.com/libsdl-org/$upstream/releases/download/release-$version/$archive" -o "$sdk/$archive"
        tar -xzf "$sdk/$archive" -C "$sdk"
    fi
    includes+=("-I$directory/$target/include" "-I$directory/$target/include/SDL2")
    libraries+=("-L$directory/$target/lib")
    cp "$directory/$target/bin/$name.dll" "$out/"
    cp "$directory/LICENSE.txt" "$out/licenses/$name.txt"
done

"$target-windres" assets/TerminaTracker.rc -O coff -o build/windows-icon.o
"$target-gcc" -std=gnu11 -O2 -finput-charset=UTF-8 -fexec-charset=UTF-8 \
    -DWASM_RT_USE_MMAP=0 -DWASM_RT_MAX_CALL_STACK_DEPTH=4096 \
    "${includes[@]}" -Ibuild -Ibuild/wabt -Inative \
    native/{main,art,storage}.c build/tracker.c build/wabt/wasm-rt-{impl,mem-impl,exceptions-impl}.c build/windows-icon.o \
    "${libraries[@]}" -static-libgcc -mwindows -Wl,--stack,16777216 \
    -lSDL2_image -lSDL2_ttf -lSDL2 -lcomdlg32 -lshell32 -o "$out/TerminaTracker.exe"

cp assets/TerminaTracker.jpg "$out/"
cp assets/public-art/{background,item-icons,reward-icons,rupee}.png "$out/"
cp ../THIRD_PARTY_NOTICES.txt "$out/licenses/"
