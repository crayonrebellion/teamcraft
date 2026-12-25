# Makes the programs for Windows and Linux, and tests the game on Linux.
# Usage: see build.sh in this folder.

FROM rust:1-bookworm AS base
RUN dpkg --add-architecture amd64 && apt-get update && apt-get install -y --no-install-recommends \
    pkg-config gcc-x86-64-linux-gnu libc6-dev-amd64-cross gcc-mingw-w64-x86-64 \
    libasound2-dev libudev-dev libasound2-dev:amd64 libudev-dev:amd64 mesa-vulkan-drivers
RUN rustup target add x86_64-unknown-linux-gnu x86_64-pc-windows-gnu && rustup component add clippy
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
    CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
    PKG_CONFIG_ALLOW_CROSS=1 \
    PKG_CONFIG_LIBDIR_x86_64_unknown_linux_gnu=/usr/lib/x86_64-linux-gnu/pkgconfig:/usr/share/pkgconfig
WORKDIR /src
COPY . .
# Cargo compares the times of the files with its saved results. New times make sure that it uses the newest code.
RUN find app crates -type f -exec touch {} +

FROM base AS build-linux
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target,sharing=locked \
    cargo build --locked --release -p glimmerdeep --target x86_64-unknown-linux-gnu && mkdir /out && x86_64-linux-gnu-strip -o /out/glimmerdeep target/x86_64-unknown-linux-gnu/release/glimmerdeep

FROM base AS build-windows
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target,sharing=locked \
    cargo build --locked --release -p glimmerdeep --target x86_64-pc-windows-gnu && mkdir /out && x86_64-w64-mingw32-strip -o /out/Glimmerdeep.exe target/x86_64-pc-windows-gnu/release/glimmerdeep.exe && \
    x86_64-w64-mingw32-objdump -p /out/Glimmerdeep.exe | grep "DLL Name" | sort > /out/dlls.txt

# Runs the tests and makes pictures of the game with a graphics device in software.
FROM base AS run-tests
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/src/target,sharing=locked \
    mkdir /out && cargo test --locked --release --workspace 2>&1 | tee /out/tests.txt | grep -E "^test |test result|panicked" ; \
    cargo build --locked --release -p glimmerdeep && timeout 200 target/release/glimmerdeep --demo-look /out --no-window ; ls /out

FROM scratch AS linux
COPY --from=build-linux /out/ /
FROM scratch AS windows
COPY --from=build-windows /out/ /
FROM scratch AS tests
COPY --from=run-tests /out/ /
