#!/bin/sh
# The launcher compiled for x86-64 musl, in Alpine 3.22, like the game's tools/ci/build-musl.sh
# (launcher-musl.yml runs this in rust:alpine3.22 on the Ubuntu host), without release
# credentials: a CI artifact for musl desktops, not a release.
set -eu

# The look's font stack asks pkg-config for fontconfig (gpui's font-kit), and the window
# system's xkbcommon, XCB and freetype are linked against Alpine's own libraries here; at
# runtime a musl desktop needs their non-dev packages (libxkbcommon, libxkbcommon-x11, libxcb,
# freetype, fontconfig).
apk add --no-cache build-base pkgconf linux-headers git bash fontconfig-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libxcb-dev freetype-dev
git config --global --add safe.directory /work
# The shared pin (tools/ci/rust-version), not the image's bundled Rust or the moving stable
# channel. On Alpine the toolchain is the musl host's own, so its target needs no adding.
bash tools/ci/rustup_install.sh --profile minimal
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Like the game: musl dynamically, so the windowing and graphics libraries are this system's
# at runtime, and Alpine's libraries are linked instead of Ubuntu's glibc ones.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
cargo build --release --locked --target "$target" --manifest-path launcher/Cargo.toml
bin="launcher/target/$target/release"

# Even --help must never touch real player data (AGENTS.md): fresh homes for the smoke run.
export HORIZON_HOME="$(mktemp -d)"
export HORIZON_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export HORIZON_LAUNCHER_NO_SELF_UPDATE=1 HORIZON_NO_AUDIO=1
export HORIZON_TELEMETRY_URL=off HORIZON_NO_KEYCHAIN=1
"$bin/horizon-launcher" --help > "$HORIZON_LAUNCHER_HOME/launcher-help"
grep -q -- 'prepare' "$HORIZON_LAUNCHER_HOME/launcher-help"
"$bin/horizon-launcher" prepare --help > /dev/null

mkdir -p dist
cp -f "$bin/horizon-launcher" dist/horizon-launcher-linux-musl-x86_64
(cd dist && sha256sum horizon-launcher-linux-musl-x86_64 > horizon-launcher-linux-musl-x86_64.sha256)
