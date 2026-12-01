#!/bin/sh
# Called inside rust:alpine3.22 by .github/workflows/musl.yml, without release credentials:
# the launcher compiled against musl (the same dynamic-musl link tools/ci/build-musl.sh uses for
# the game — static musl cannot dlopen the graphics/window libraries), then run headless: --help,
# the owner gate still standing by default, and free play (`HORIZON_FREE_MINECRAFT=1`) passing it.
set -eu

apk add --no-cache build-base pkgconf linux-headers python3 git bash \
  libxkbcommon-dev libxkbcommon-x11 libx11-dev libxcb-dev wayland-dev \
  fontconfig-dev freetype-dev vulkan-dev alsa-lib-dev eudev-dev
git config --global --add safe.directory /work
# Match the shared release/SDK pin, not the image's bundled Rust or the moving stable channel.
bash tools/ci/rustup_install.sh --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Static musl cannot dlopen the graphics/window libraries. Keep audio and controllers, and
# link against Alpine's native libraries rather than Ubuntu's glibc libraries.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
cd launcher
cargo build --release --locked --target "$target"
bin="target/$target/release/horizon-launcher"

# Even --help must never touch real player data (AGENTS.md).
scratch="$(mktemp -d)"
export HORIZON_HOME="$scratch/game"
export HORIZON_LAUNCHER_HOME="$scratch/launcher"
export XDG_DATA_HOME="$scratch/data"
export XDG_CONFIG_HOME="$scratch/config"
export HORIZON_LAUNCHER_TRASH="$scratch/trash"
export HORIZON_LAUNCHER_CLIPBOARD="$scratch/clipboard"
export HORIZON_LAUNCHER_DESKTOP="$scratch/desktop"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1
export HORIZON_TELEMETRY_URL=off HORIZON_NO_KEYCHAIN=1 HORIZON_MSA_CLIENT_ID=test-client
"$bin" --help | grep -q -- '--prepare'

# The gate tests themselves, on musl: the refusal stands without the flag, free play passes it
# (launcher/tests/{owner_gate,free_play}.rs).
cargo test --release --locked --target "$target" --test owner_gate --test free_play
rm -rf "$scratch"
