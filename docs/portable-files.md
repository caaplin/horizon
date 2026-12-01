# Portable files: play without a Microsoft account

The owner gate asks for a Microsoft account that owns Minecraft: Java Edition before Play, and
before the launcher downloads the game's files from Mojang. The portable files mode
(`Settings::portable_files`) is the way through for a player who has none:

- **An install that has the version first.** The launcher looks in the folders it always looks
  in (the official launcher's, Prism Launcher, MultiMC, the Modrinth App, ATLauncher,
  GDLauncher, Dawn Client, and the folder chosen in Settings), and prepares from the player's
  own files as usual. `~/.minecraft` holding the pinned version is enough; nothing is
  downloaded then.
- **Else Mojang's public servers.** When no install has the version, the launcher downloads the
  pinned version's files — the version JSON, the client jar, this system's libraries and the
  assets — straight from Mojang's own distribution servers (piston-meta, piston-data and
  resources.download.minecraft.net), the same files an owner's download fetches, with the same
  size and sha1 checks. Nothing comes from anywhere else, and nothing of Mojang's is committed
  or shipped.
- **The game plays offline.** With no account there is no session file: the game starts
  offline, like an account that can't be renewed this once. A signed-in account still plays as
  itself whenever its session renews.

## Turning it on

- The owner gate's screen: **Continue without an account** (both looks). The screen closes and
  the refused play starts again.
- `horizon-launcher prepare --portable` — prepares the version without an account, and
  remembers the choice for Play.
- `horizon-launcher settings portable-files on|off`.

The mode never asks Microsoft, and a download that fails says so without mentioning a sign-in.
Signing in later still works and is unchanged.

Playing Minecraft: Java Edition still needs a licence, per the Minecraft EULA. The mode exists
so the launcher and the game run where no Microsoft sign-in can (musl desktops, CI, machines
without a keychain), and so a player's own files are enough.
