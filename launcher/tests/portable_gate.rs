//! The portable files mode from the outside: no account in the launcher at all, and neither
//! `prepare --portable` nor Play asks for a Microsoft sign-in. The pinned version comes from
//! an install when one has it, and otherwise from Mojang's public servers — reached here
//! through a dead proxy, so the tests never download anything.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const REFUSED: &str =
    "Sign in with a Microsoft account that owns Minecraft: Java Edition to play";

/// Fresh homes with one installed (not prepared) version, as the owner gate's own test makes
/// them, plus the settings the case needs.
fn home(name: &str, settings: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("horizon-portable-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let version = root.join("launcher/versions/v2026.10.27.01");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join(".installed"), "").unwrap();
    std::fs::write(
        version.join("research-lock.json"),
        std::fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../research-lock.json"),
        )
        .unwrap(),
    )
    .unwrap();
    std::fs::write(root.join("launcher/settings.json"), settings).unwrap();
    root
}

fn launcher(root: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_horizon-launcher"));
    cmd.args(args)
        .env("HORIZON_HOME", root.join("game"))
        .env("HORIZON_LAUNCHER_HOME", root.join("launcher"))
        .env("XDG_DATA_HOME", root.join("data"))
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("HORIZON_LAUNCHER_NO_SELF_UPDATE", "1")
        .env("HORIZON_NO_AUDIO", "1")
        .env("HORIZON_TELEMETRY_URL", "off")
        // Memory only: the test never reads the player's keychain.
        .env("HORIZON_NO_KEYCHAIN", "1")
        .env("HORIZON_MSA_CLIENT_ID", "test-client")
        // No downloads in the tests: every request goes to a port that refuses at once, so a
        // portable download fails fast instead of touching Mojang's servers.
        .env("HTTPS_PROXY", "http://127.0.0.1:9")
        .env("HTTP_PROXY", "http://127.0.0.1:9");
    cmd
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn prepare_portable_downloads_without_an_owner() {
    let root = home("prepare", "{}");
    let out = launcher(
        &root,
        &["prepare", "--portable", "--version", "v2026.10.27.01"],
    )
    .current_dir(&root)
    .env("HOME", &root)
    .env("HORIZON_LAUNCHER_TRASH", root.join("trash"))
    .env("HORIZON_LAUNCHER_CLIPBOARD", root.join("clipboard"))
    .env("HORIZON_LAUNCHER_DESKTOP", root.join("desktop"))
    .output()
    .unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    // The portable path went to Mojang's public servers with no account, and failed only on
    // the proxy: no sign-in sentence anywhere.
    assert!(said.contains("public servers"), "{said}");
    assert!(said.contains("without an account"), "{said}");
    assert!(!said.contains(REFUSED), "{said}");
    // The choice is remembered, so Play skips the sign-in too.
    let settings = std::fs::read_to_string(root.join("launcher/settings.json")).unwrap();
    assert!(settings.contains("portable_files"), "{settings}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn play_without_an_owner_with_portable_files() {
    let root = home("play", r#"{"portable_files":true}"#);
    let out = launcher(&root, &["play"])
        .current_dir(&root)
        .output()
        .unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    // The gate let it through (the version simply isn't prepared here): no refusal, and no
    // sign-in hint.
    assert!(!said.contains(REFUSED), "{said}");
    assert!(!said.contains("horizon-launcher account sign-in"), "{said}");
    let _ = std::fs::remove_dir_all(&root);
}
