# Makes the programs for Windows and Linux on one computer, for Intel and ARM processors. It also tests the game on Linux.
# Usage: see build.sh and test.sh in this folder. They give the values PROGRAM and NAME from the file game.sh.

FROM rust:1-bookworm AS base
RUN dpkg --add-architecture amd64 && apt-get update && apt-get install -y --no-install-recommends \
    pkg-config gcc-x86-64-linux-gnu libc6-dev-amd64-cross \
    libasound2-dev libudev-dev libasound2-dev:amd64 libudev-dev:amd64 mesa-vulkan-drivers \
    xvfb xauth openbox xdotool imagemagick libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2 libxkbcommon-x11-0 xkb-data
# This compiler for Windows comes from the LLVM project "llvm-mingw". Debian has no compiler for Windows on ARM.
# Its linker for Intel is too old for Rust 1.101, and it makes programs that stop when they start.
ADD --checksum=sha256:8285046ceb5fb848bcdb8db2bdaef075725453b128ab339f8d4498140dd62eb5 \
    https://github.com/mstorsjo/llvm-mingw/releases/download/20261215/llvm-mingw-20261215-ucrt-ubuntu-22.04-aarch64.tar.xz /tmp/llvm-mingw.tar.xz
RUN mkdir /opt/llvm-mingw && tar -xf /tmp/llvm-mingw.tar.xz -C /opt/llvm-mingw --strip-components 1 && rm /tmp/llvm-mingw.tar.xz
RUN rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-gnullvm aarch64-pc-windows-gnullvm && rustup component add clippy
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
    CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=/opt/llvm-mingw/bin/x86_64-w64-mingw32-clang \
    CC_x86_64_pc_windows_gnullvm=/opt/llvm-mingw/bin/x86_64-w64-mingw32-clang \
    AR_x86_64_pc_windows_gnullvm=/opt/llvm-mingw/bin/llvm-ar \
    CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER=/opt/llvm-mingw/bin/aarch64-w64-mingw32-clang \
    CC_aarch64_pc_windows_gnullvm=/opt/llvm-mingw/bin/aarch64-w64-mingw32-clang \
    AR_aarch64_pc_windows_gnullvm=/opt/llvm-mingw/bin/llvm-ar \
    PKG_CONFIG_ALLOW_CROSS=1 \
    PKG_CONFIG_LIBDIR_x86_64_unknown_linux_gnu=/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/share/pkgconfig
# The icon of the programs for Windows needs the tool "llvm-windres". The usual tools of Debian stay first.
ENV PATH=$PATH:/opt/llvm-mingw/bin
WORKDIR /src
COPY . .
# Cargo compares the times of the files with its saved results. New times make sure that it uses the newest code.
RUN find crates -type f -exec touch {} +

FROM base AS build-linux
ARG PROGRAM
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=$PROGRAM-linux,target=/src/target,sharing=locked \
    cargo build --locked --release -p $PROGRAM --target x86_64-unknown-linux-gnu --target aarch64-unknown-linux-gnu && \
    mkdir -p /out/Intel /out/ARM && \
    cp target/x86_64-unknown-linux-gnu/release/$PROGRAM /out/Intel/ && \
    cp target/aarch64-unknown-linux-gnu/release/$PROGRAM /out/ARM/

FROM base AS build-windows
ARG PROGRAM NAME
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=$PROGRAM-windows,target=/src/target,sharing=locked \
    cargo build --locked --release -p $PROGRAM --target x86_64-pc-windows-gnullvm --target aarch64-pc-windows-gnullvm && \
    mkdir -p /out/Intel /out/ARM && \
    cp target/x86_64-pc-windows-gnullvm/release/$PROGRAM.exe "/out/Intel/$NAME.exe" && \
    cp target/aarch64-pc-windows-gnullvm/release/$PROGRAM.exe "/out/ARM/$NAME.exe" && \
    python3 packaging/windows/check-program.py "/out/Intel/$NAME.exe" "/out/ARM/$NAME.exe"

# Runs the code checks and the tests, and starts the game in a real window. A step that fails stops the next steps.
# The script window-test.sh clicks through the game.
FROM base AS run-linux-tests
ARG PROGRAM
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=$PROGRAM-tests,target=/src/target,sharing=locked \
    mkdir /out && { cargo clippy --locked --workspace --all-targets -- -D warnings && \
    cargo test --locked --workspace 2>&1 | tee /out/tests.txt && \
    cargo build --locked -p $PROGRAM && \
    bash packaging/linux/window-test.sh target/debug/$PROGRAM /out 2>&1 | tee /out/window.txt ; } ; \
    echo $? > /out/exit-code.txt

# Makes the tests as Windows programs for ARM. The script test.sh runs them with Wine. The saved results make the next build faster.
FROM base AS build-windows-tests
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=family-games-windows-tests,target=/src/target,sharing=locked \
    mkdir /out && cargo test --locked --workspace --no-run --target aarch64-pc-windows-gnullvm --message-format=json > /tmp/build.json && \
    python3 packaging/windows/collect-tests.py /tmp/build.json /out

# Makes the files for the players from the programs: one installer for Windows, and two AppImage files for Linux.
FROM debian:bookworm-slim AS tools
RUN apt-get update && apt-get install -y --no-install-recommends nsis squashfs-tools
ADD --chmod=644 --checksum=sha256:2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64 /start/Intel
ADD --chmod=644 --checksum=sha256:00cbdfcf917cc6c0ff6d3347d59e0ca1f7f45a6df1a428a0d6d8a78664d87444 \
    https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-aarch64 /start/ARM
WORKDIR /files
RUN mkdir /out

FROM tools AS make-windows
ARG PROGRAM NAME FILE VERSION
COPY --from=build-windows /out/ .
COPY packaging/windows/installer.nsi packaging/licenses.html packaging/art/windows-side.bmp packaging/art/windows-top.bmp crates/app/assets/icon.ico ./
RUN makensis -V2 -WX "-DNAME=$NAME" "-DFILE=$FILE" "-DPROGRAM=$PROGRAM" "-DVERSION=$VERSION" installer.nsi

FROM tools AS make-linux
ARG PROGRAM NAME FILE
COPY --from=build-linux /out/ .
COPY packaging/linux/make-appimage.sh packaging/licenses.html crates/app/assets/window.png ./
RUN for kind in Intel ARM; do bash make-appimage.sh "$kind/$PROGRAM" "$NAME" "$PROGRAM" "/start/$kind" "/out/$FILE-$kind.AppImage" || exit 1; done

FROM scratch AS linux
COPY --from=make-linux /out/ /
FROM scratch AS windows
COPY --from=make-windows /out/ /
FROM scratch AS linux-tests
COPY --from=run-linux-tests /out/ /
FROM scratch AS windows-test-programs
COPY --from=build-windows-tests /out/ /
