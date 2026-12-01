//! Free play from the outside: with `HORIZON_FREE_MINECRAFT=1` and no account that owns
//! Minecraft: Java Edition, `horizon-launcher play` passes the owner gate (it stops at the
//! preparation the version still needs), and the `settings` command turns the same bypass on
//! for the window. Without the flag the refusal in `owner_gate.rs` still stands.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The refusal `owner_gate.rs` pins as the default.
const REFUSED: &str = "Sign in with a Microsoft account that owns Minecraft: Java Edition to play.";

/// A fresh home with one installed (not prepared) version, as an owner-gate test has it.
fn home(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("horizon-free-play-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let version = root.join("launcher/versions/v2026.10.27.01");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(version.join(".installed"), "").unwrap();
    std::fs::write(
        root.join("launcher/accounts.json"),
        r#"{"accounts":[],"selected":null,"offline":[],"offline_selected":null}"#,
    )
    .unwrap();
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
        .env("HORIZON_NO_KEYCHAIN", "1")
        .env("HORIZON_MSA_CLIENT_ID", "test-client");
    cmd
}

fn text(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

#[test]
fn free_play_passes_the_owner_gate() {
    let root = home("play");
    // With free play on, no owner is asked: Play runs past the gate and stops at the
    // preparation this home doesn't have, which is the next real step.
    let out = launcher(&root, &["play"])
        .env("HORIZON_FREE_MINECRAFT", "1")
        .output()
        .unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    assert!(!said.contains(REFUSED), "{said}");
    assert!(said.contains("is not prepared yet"), "{said}");
    // The same home without the flag: the refusal stands, as `owner_gate.rs` pins it.
    let out = launcher(&root, &["play"]).output().unwrap();
    let said = text(&out);
    assert!(!out.status.success(), "{said}");
    assert!(said.contains(REFUSED), "{said}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_settings_command_turns_free_play_on() {
    let root = home("settings");
    let out = launcher(&root, &["settings", "free-minecraft", "on"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let out = launcher(&root, &["settings"]).output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("\"free_minecraft\": true"),
        "{}",
        text(&out)
    );
    let _ = std::fs::remove_dir_all(&root);
}
