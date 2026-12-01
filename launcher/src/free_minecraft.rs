//! Play without an account that owns Minecraft: Java Edition (`free_minecraft` in
//! `settings.json`, `HORIZON_FREE_MINECRAFT=1` in the environment). The owner gate then stands
//! aside: a preparation finds the player's own install (`sources::resolve`, the official
//! launcher's folder among them) or downloads the pinned version from Mojang's public files the
//! way portablemc and other launchers do — the version JSON, the client jar, this system's
//! libraries and the assets, each checked against its sha1 (`mojang.rs`, `sources.rs`) — and the
//! game starts with an offline session (`account::session_for_game`). Nothing of Mojang's is
//! part of Horizon, no download skips a hash check, and the sign-in still wins when one exists:
//! free play is only what a refusal falls back to.

use crate::backend::Settings;

/// Set to `1` to turn free play on without the setting (the command line, CI, musl smoke runs).
pub const ENV: &str = "HORIZON_FREE_MINECRAFT";

/// What the game is told instead of a sign-in when it starts this way.
pub const NOTICE: &str = "Free play: no Microsoft account, playing offline.";

/// Whether the environment turns free play on.
pub fn by_env() -> bool {
    std::env::var_os(ENV).as_deref() == Some(std::ffi::OsStr::new("1"))
}

/// Whether free play is on now: the environment, or the launcher's setting. Called when a game
/// starts or a download begins, not per frame; the window reads its own copy of the setting.
pub fn active() -> bool {
    by_env() || Settings::load().free_minecraft
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_from_before_the_feature_stay_off() {
        // Every settings.json written before free play existed must load with it off: the
        // owner gate is the default, only a player who turns it on leaves.
        let old: Settings = serde_json::from_str(r#"{"owner_notice_seen": true}"#).unwrap();
        assert!(!old.free_minecraft);
        let on: Settings = serde_json::from_str(r#"{"free_minecraft": true}"#).unwrap();
        assert!(on.free_minecraft);
    }
}
