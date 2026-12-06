#!/usr/bin/env bash
set -euo pipefail
kind="$1"
platform="$2"
target="$3"
triplet="$4"
export DEBIAN_FRONTEND=noninteractive
# Bound acquisition retries in every dependency-install phase, including desktop packages.
printf '%s\n' 'Acquire::Retries "3";' 'Acquire::http::Timeout "30";' 'Acquire::https::Timeout "30";' > /etc/apt/apt.conf.d/80-component-retries
# archive.ubuntu.com is unreliable from CI runners (connection refused or
# timeout). Canonical's Azure mirror serves the same bionic archive.
if [[ -f /etc/apt/sources.list ]]; then
    sed -i 's|http://archive.ubuntu.com/ubuntu|http://azure.archive.ubuntu.com/ubuntu|g; s|http://security.ubuntu.com/ubuntu|http://azure.archive.ubuntu.com/ubuntu|g' /etc/apt/sources.list
fi
# archive.ubuntu.com occasionally refuses connections from runners; retry
# the index update and install before declaring the environment unusable.
for attempt in 1 2 3; do
    apt-get update && break
    if [[ "$attempt" == 3 ]]; then
        echo "apt-get update failed after 3 attempts" >&2
        exit 1
    fi
    sleep $((attempt * 15))
done
for attempt in 1 2 3; do
    apt-get install -y --no-install-recommends build-essential gcc-8 g++-8 ca-certificates curl git unzip zip xz-utils pkg-config libssl-dev zlib1g-dev libffi-dev libbz2-dev liblzma-dev libreadline-dev libsqlite3-dev autoconf autoconf-archive automake libtool ninja-build nasm musl && break
    if [[ "$attempt" == 3 ]]; then
        echo "dependency install failed after 3 attempts" >&2
        exit 1
    fi
    apt-get update && sleep $((attempt * 15))
done
export CC=gcc-8 CXX=g++-8
export VCPKG_MAX_CONCURRENCY=3 CARGO_BUILD_JOBS=3
# Never acquire host executables built against a newer glibc.
export VCPKG_FORCE_SYSTEM_BINARIES=1
mkdir -p /opt/component-tools
if [[ ! -x /opt/component-tools/bin/python3.13 ]]; then
    curl -fL --retry 3 https://www.python.org/ftp/python/3.13.5/Python-3.13.5.tgz -o /tmp/python.tgz
    tar -xf /tmp/python.tgz -C /tmp
    pushd /tmp/Python-3.13.5
    ./configure --prefix=/opt/component-tools --with-ensurepip=install
    make -j3
    make install
    popd
fi
export PATH="/opt/component-tools/bin:$PATH"
if [[ ! -x /opt/component-tools/bin/cargo ]]; then
    curl -fL --retry 3 "https://static.rust-lang.org/dist/rust-1.99.0-${target}.tar.xz" -o /tmp/rust.tar.xz
    tar -xf /tmp/rust.tar.xz -C /tmp
    "/tmp/rust-1.99.0-${target}/install.sh" --prefix=/opt/component-tools --without=rust-docs
fi
cd /workspace
git config --global --add safe.directory /workspace
# Actions restores this pinned checkout as the runner user; the Ubuntu container runs as root.
git config --global --add safe.directory /workspace/desk-engine/target/drmtap/source
export CARGO_BUILD_TARGET="$target"
if [[ "$kind" == desk ]]; then
    # A restored marker covers the old tool key; regenerate it only after all tools validate.
    rm -f /opt/component-tools/.ready
    # System dependency list and LLVM/vcpkg pins come from RustDesk's flutter-build.yml.
    apt-get install -y --no-install-recommends clang-10 libclang-10-dev llvm-10-dev libasound2-dev libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev libgtk-3-dev libpulse-dev libva-dev libxcb-randr0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcb-shm0-dev libxdo-dev libxfixes-dev libxrandr-dev libxtst-dev libxkbcommon-dev libudev-dev libdbus-1-dev libegl1-mesa-dev libgles2-mesa-dev libgbm-dev libdrm-dev
    export LIBCLANG_PATH=/usr/lib/llvm-10/lib
    python3.13 -m pip install 'meson==1.9.0'
    if ! /opt/component-tools/bin/meson --version; then
        python3.13 -m pip install --force-reinstall 'meson==1.9.0'
    fi
    [[ "$(/opt/component-tools/bin/meson --version)" == 1.9.0 ]]
    # The pinned vcpkg requires CMake 4.4, whose bundled curl requires OpenSSL 3; Ubuntu 18.04 provides OpenSSL 1.1.
    # Build this tooling dependency against the same old glibc instead of changing the build image.
    if [[ ! -f /opt/component-tools/openssl/lib/libssl.a ]]; then
        curl -fL --retry 3 https://github.com/openssl/openssl/releases/download/openssl-3.5.4/openssl-3.5.4.tar.gz -o /tmp/openssl.tar.gz
        tar -xf /tmp/openssl.tar.gz -C /tmp
        pushd /tmp/openssl-3.5.4
        ./Configure no-shared no-tests --prefix=/opt/component-tools/openssl --libdir=lib
        make -j3
        make install_sw
        popd
    fi
    if [[ ! -x /opt/component-tools/bin/cmake ]] || [[ "$(cmake --version | head -n1)" != "cmake version 4.4.0" ]]; then
        curl -fL --retry 3 https://github.com/Kitware/CMake/releases/download/v4.4.0/cmake-4.4.0.tar.gz -o /tmp/cmake.tar.gz
        tar -xf /tmp/cmake.tar.gz -C /tmp
        pushd /tmp/cmake-4.4.0
        ./bootstrap --prefix=/opt/component-tools --parallel=3 -- -DCMAKE_USE_OPENSSL=ON -DOPENSSL_ROOT_DIR=/opt/component-tools/openssl -DOPENSSL_USE_STATIC_LIBS=TRUE
        make -j3
        make install
        popd
    fi
    if [[ "$platform" == linux-x64 && ! -x /opt/component-tools/bin/nasm ]]; then
        # CMake's NASM include flags require the modern directory handling used by vcpkg.
        curl -fL --retry 3 https://www.nasm.us/pub/nasm/releasebuilds/3.01/nasm-3.01.tar.xz -o /tmp/nasm.tar.xz || \
            curl -fL --retry 3 https://www.nasm.dev/pub/nasm/releasebuilds/3.01/nasm-3.01.tar.xz -o /tmp/nasm.tar.xz
        tar -xf /tmp/nasm.tar.xz -C /tmp
        pushd /tmp/nasm-3.01
        ./configure --prefix=/opt/component-tools --disable-doc
        make -j3
        make install
        popd
        nasm -v
    fi
    python3.13 scripts/prepare_sources.py
    python3.13 scripts/build_engine.py --prepare-only
    python3.13 scripts/prepare_linux_native.py
    export VCPKG_ROOT=/workspace/artifacts/vcpkg
    export VCPKG_INSTALLED_ROOT="$VCPKG_ROOT/installed"
    export VCPKG_DEFAULT_TRIPLET="$triplet" VCPKG_DEFAULT_HOST_TRIPLET="$triplet"
    export VCPKG_BINARY_SOURCES="clear;files,/workspace/.ci-cache/vcpkg,readwrite"
    if [[ ! -d "$VCPKG_ROOT/.git" ]]; then
        git init "$VCPKG_ROOT"
        git -C "$VCPKG_ROOT" remote add origin https://github.com/microsoft/vcpkg.git
        git -C "$VCPKG_ROOT" fetch origin 9e593bb18ea69cc5095e012465dcd675a822ed0d
        git -C "$VCPKG_ROOT" checkout --detach FETCH_HEAD
    fi
    # Versioned manifest ports refer to historical git trees, beyond the pinned HEAD tree.
    if [[ "$(git -C "$VCPKG_ROOT" rev-parse --is-shallow-repository)" == true ]]; then
        git -C "$VCPKG_ROOT" fetch --unshallow origin 9e593bb18ea69cc5095e012465dcd675a822ed0d
    fi
    # Build the C++17 tool on both CPUs: a musl executable cannot load glibc libcurl.
    # Tools and target dependencies use the Ubuntu 18.04 glibc compiler/sysroot.
    python3.13 scripts/prepare_vcpkg_tool.py
    if [[ -x /opt/component-tools/bin/component-vcpkg ]]; then
        cp /opt/component-tools/bin/component-vcpkg "$VCPKG_ROOT/vcpkg"
    else
        "$VCPKG_ROOT/bootstrap-vcpkg.sh" -musl -disableMetrics
        cp "$VCPKG_ROOT/vcpkg" /opt/component-tools/bin/component-vcpkg
    fi
    "$VCPKG_ROOT/vcpkg" version --disable-metrics
    printf "%s\n" "cmake-4.4.0 rust-1.99.0 vcpkg-9e593 libdl" > /opt/component-tools/.ready
    # LLVM 10 includes the ARM64 NEON store intrinsics absent from Ubuntu's GCC 8.
    # Keep the Ubuntu 18 system headers, libstdc++ and glibc baseline.
    if [[ "$platform" == linux-arm64 ]]; then
        export CC=clang-10 CXX=clang++-10
        export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=clang-10
        python3.13 /workspace/ci/patch_clang10_neon.py
    fi
    pushd artifacts/rustdesk-engine-src
    if ! "$VCPKG_ROOT/vcpkg" install --triplet "$triplet" --host-triplet "$triplet" --overlay-triplets=/workspace/ci/triplets --x-install-root="$VCPKG_INSTALLED_ROOT"; then
        python3.13 /workspace/ci/native_failure.py "$VCPKG_ROOT/buildtrees"
        exit 1
    fi
    popd
    export PKG_CONFIG_PATH="$VCPKG_INSTALLED_ROOT/$triplet/lib/pkgconfig:$VCPKG_INSTALLED_ROOT/$triplet/share/pkgconfig"
    python3.13 scripts/check_video_native.py "$VCPKG_INSTALLED_ROOT/$triplet/lib/libavcodec.a" "$platform"
    # Opus pkg-config exposes include/opus, while magnum-opus includes opus/opus_multistream.h.
    export BINDGEN_EXTRA_CLANG_ARGS="-I$VCPKG_INSTALLED_ROOT/$triplet/include"
    export SODIUM_LIB_DIR="$VCPKG_INSTALLED_ROOT/$triplet/lib"
    unset SODIUM_STATIC SODIUM_SHARED
    export DESK_STATIC_CODEC_DIR="$VCPKG_INSTALLED_ROOT/$triplet/lib"
    export DESK_STATIC_FFMPEG_DIR="$VCPKG_INSTALLED_ROOT/$triplet/lib"
    # libyuv's vcpkg port does not ship a pkg-config descriptor.
    mkdir -p "$VCPKG_INSTALLED_ROOT/$triplet/lib/pkgconfig"
    cat > "$VCPKG_INSTALLED_ROOT/$triplet/lib/pkgconfig/libyuv.pc" <<EOF
prefix=$VCPKG_INSTALLED_ROOT/$triplet
libdir=\${prefix}/lib
includedir=\${prefix}/include
Name: libyuv
Description: libyuv from the pinned RustDesk vcpkg manifest
Version: 1.0
Libs: -L\${libdir} -lyuv
Cflags: -I\${includedir}
EOF
    python3.13 scripts/build_engine.py
    cargo test --manifest-path desk-engine/Cargo.toml --locked --release --lib video_ -- --test-threads=1
    export DESK_ENGINE_LIB_DIR="/workspace/desk-engine/target/$target/release"
fi
if [[ "$kind" == webservice ]]; then
    cargo build --locked --release --features desk-engine --bin web-service
    cargo test --locked --lib
    # The independently released VNC DLL is loaded by the real host in the regression test.
    test_vnc_library="$(python3.13 ci/unpack_test_plugin.py "$platform")"
    export WEBSERVICE_TEST_VNC_LIBRARY="$test_vnc_library"
    cargo test --locked --test dynamic_plugins
else
    cargo build --locked --release --lib
    cargo test --locked --lib
fi
python3.13 ci/package.py "$kind" --platform "$platform"
