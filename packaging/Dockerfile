# Makes the programs for Windows and Linux, and tests the game on Linux.
# Usage: see build.sh and test.sh in this folder.

FROM rust:1-bookworm AS base
RUN dpkg --add-architecture amd64 && apt-get update && apt-get install -y --no-install-recommends \
    pkg-config gcc-x86-64-linux-gnu libc6-dev-amd64-cross gcc-mingw-w64-x86-64 \
    libasound2-dev libudev-dev libasound2-dev:amd64 libudev-dev:amd64 mesa-vulkan-drivers \
    xvfb xauth openbox xdotool imagemagick libx11-6 libx11-xcb1 libxcursor1 libxi6 libxrandr2 libxkbcommon-x11-0 xkb-data
RUN rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu && rustup component add clippy
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
    CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    PKG_CONFIG_ALLOW_CROSS=1 \
    PKG_CONFIG_LIBDIR_x86_64_unknown_linux_gnu=/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/share/pkgconfig
WORKDIR /src
COPY . .
# Cargo compares the times of the files with its saved results. New times make sure that it uses the newest code.
RUN find crates -type f -exec touch {} +

FROM base AS build-linux
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=glimmerdeep-linux,target=/src/target,sharing=locked \
    cargo build --locked --release -p glimmerdeep --target x86_64-unknown-linux-gnu && mkdir /out && x86_64-linux-gnu-strip -o /out/glimmerdeep target/x86_64-unknown-linux-gnu/release/glimmerdeep

FROM base AS build-windows
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=glimmerdeep-windows,target=/src/target,sharing=locked \
    cargo build --locked --release -p glimmerdeep --target x86_64-pc-windows-gnu && mkdir /out && x86_64-w64-mingw32-strip -o /out/Glimmerdeep.exe target/x86_64-pc-windows-gnu/release/glimmerdeep.exe && \
    x86_64-w64-mingw32-objdump -p /out/Glimmerdeep.exe | grep "DLL Name" | sort > /out/dlls.txt

# Runs the tests, and starts the game in a real window.
# A step that fails stops the next steps.
# The test "--demo-look" does not run here, because a graphics device in software is too slow for all the pictures.
FROM base AS run-linux-tests
SHELL ["/bin/bash", "-o", "pipefail", "-c"]
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=glimmerdeep-tests,target=/src/target,sharing=locked \
    mkdir /out && { cargo test --locked --release --workspace 2>&1 | tee /out/tests.txt && \
    cargo build --locked --release -p glimmerdeep && \
    xvfb-run -s "-screen 0 1000x700x24" bash packaging/linux/window-test.sh target/release/glimmerdeep /out 2>&1 | tee /out/window.txt ; } ; \
    echo $? > /out/exit-code.txt

# Makes the tests as Windows programs. The script test.sh runs them with Wine. The three games share the saved results, because they use almost the same libraries.
FROM base AS build-windows-tests
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,id=family-games-windows-tests,target=/src/target,sharing=locked \
    mkdir /out && cargo test --locked --workspace --no-run --target x86_64-pc-windows-gnu --message-format=json > /tmp/build.json && \
    python3 packaging/windows/collect-tests.py /tmp/build.json /out

FROM scratch AS linux
COPY --from=build-linux /out/ /
FROM scratch AS windows
COPY --from=build-windows /out/ /
FROM scratch AS linux-tests
COPY --from=run-linux-tests /out/ /
FROM scratch AS windows-test-programs
COPY --from=build-windows-tests /out/ /
