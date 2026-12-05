#!/usr/bin/env bash
# Build the one native library missing from the Loongnix archive (libyuv)
# with the buster mips64el cross GCC and install it into the sysroot.
# libyuv builds with plain cmake and no assembly hazards.
#
# Usage: ci/cross-sysroot-build-mips64el.sh <sysroot-root>
set -euo pipefail
root="$1"
tools=/opt/component-tools
cc="$tools/bin/mips64el-linux-gnuabi64-gcc"
cxx="$tools/bin/mips64el-linux-gnuabi64-g++"
[[ -x "$cc" ]] || { echo "mips64el cross GCC missing; run cross-tools.sh first" >&2; exit 1; }

work="$root/.build"
mkdir -p "$work/src"

# libyuv, pinned to the exact commit the desk vcpkg manifest uses, fetched
# from the GitHub mirror (googlesource is not reachable from every network).
if [[ ! -e "$root/usr/lib/mips64el-linux-gnuabi64/libyuv.a" && ! -e "$root/usr/lib/mips64el-linux-gnuabi64/libyuv.so" ]]; then
    curl -fL --retry 3 'https://github.com/lemenkov/libyuv/archive/d98915a654d3564e4802a0004add46221c4e4348.tar.gz' -o "$work/src/libyuv.tar.gz"
    rm -rf "$work/libyuv"
    mkdir -p "$work/libyuv"
    tar -xzf "$work/src/libyuv.tar.gz" -C "$work/libyuv" --strip-components=1
    cd "$work/libyuv"
    mkdir -p build && cd build
    # CMAKE_TRY_COMPILE_TARGET_TYPE must be a static library: the compiler
    # checks otherwise try to *run* the target binary, which cannot execute
    # on the x86_64 build host.
    cmake .. -DCMAKE_SYSTEM_NAME=Linux \
        -DCMAKE_SYSTEM_PROCESSOR=mips64el \
        -DCMAKE_TRY_COMPILE_TARGET_TYPE=STATIC_LIBRARY \
        -DCMAKE_C_COMPILER="$cc" -DCMAKE_CXX_COMPILER="$cxx" \
        -DCMAKE_SYSROOT="$root" \
        -DCMAKE_FIND_ROOT_PATH_MODE_PROGRAM=NEVER \
        -DCMAKE_FIND_ROOT_PATH_MODE_LIBRARY=ONLY -DCMAKE_FIND_ROOT_PATH_MODE_INCLUDE=ONLY \
        -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=ONLY \
        -DCMAKE_EXE_LINKER_FLAGS="-L$root/usr/mips64el-linux-gnuabi64/lib -Wl,-rpath-link,$root/usr/mips64el-linux-gnuabi64/lib" \
        -DCMAKE_SHARED_LINKER_FLAGS="-L$root/usr/mips64el-linux-gnuabi64/lib -Wl,-rpath-link,$root/usr/mips64el-linux-gnuabi64/lib" \
        -DCMAKE_INSTALL_PREFIX=/usr \
        -DCMAKE_INSTALL_LIBDIR=lib/mips64el-linux-gnuabi64 \
        -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=ON
    make -j"$(nproc)" yuv
    DESTDIR="$root" make install
    # Move from the plain /usr/lib layout into the multiarch dir if cmake
    # ignored CMAKE_INSTALL_LIBDIR above.
    if [[ -e "$root/usr/lib/libyuv.so" || -e "$root/usr/lib/libyuv.a" ]]; then
        mkdir -p "$root/usr/lib/mips64el-linux-gnuabi64"
        for library in "$root/usr/lib"/libyuv.*; do
            [[ -e "$library" || -L "$library" ]] || continue
            mv "$library" "$root/usr/lib/mips64el-linux-gnuabi64/"
        done
    fi
fi

rm -rf "$work"
