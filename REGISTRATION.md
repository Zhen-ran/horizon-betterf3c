# Registration draft (not yet submitted)

Status: local git repo only. Nothing below has been pushed, released or pull-requested.
Submitting waits until zhenran has confirmed the mod in game with his own eyes.

Note on `horizon-registry.toml`: the registry reads page fields from that file at the
repository root in the newest release tag, but the packager at this pin rejects it
anywhere in the package tree ("unexpected package path"), so it is not kept in the
tree during development. Recreate it at the root for the release tag itself (after
the `.hmod` asset is built) from the draft entry below — name, summary, description,
authors and license only — or drop it: the entry below is complete on its own and
takes precedence anyway.

How Horizon mod registration works (horizon-mods README + MOD-POLICY, checked 2026-12-31):

1. The mod's source lives in a public GitHub repository, and the built `.hmod` is
   attached to a release of that repository.
2. A pull request to [horizon-rust/horizon-mods](https://github.com/horizon-rust/horizon-mods)
   adds `mods/betterf3c.toml` (below) and `icons/betterf3c.png`, and links the release
   file in the PR description:
   `https://github.com/Zhen-ran/horizon-betterf3c/releases/download/<tag>/betterf3c.hmod`
3. Automated checks stage and hash-verify the file; a reviewer reads the entry and the
   source (native mods get a security review; no `unsafe`, no network/file/process
   access beyond the mod's own config file, no build scripts beyond the SDK's).
4. Merging publishes the page and the launcher listing.

Port promises this carries (MOD-POLICY #2/#5): the original is MIT, credited and linked
in `NOTICE`, `README.md` and the entry description below; the `source` link points at the
repository holding the exact code the release file was built from; the package icon is
the original mod's own `icon.png` from its jar, kept under its MIT licence. The registry's
reviewed engine pin (`.github/horizon-rev`) was `66610a21ef0f07dd79a9c333f58d96a10c3b4186`
when this draft was written — the same pin this mod is built for. Re-check it at submit
time; the mod is exact-build-only because of its two mixins and must be rebuilt per pin.

The draft entry below uses the `.hmod` built from this tree at draft time
(`betterf3c.hmod`, 20190 bytes). Rebuild and re-hash before submitting if the source
changes after this draft; the entry's `file`, `sha256` and `published` date must match
the release asset exactly.

```toml
id = "betterf3c"
kind = "native-mod"
name = "Better F3 C"
summary = "Replaces the F3+C debug copy with a configurable coordinate string (Basic, Advanced, /tp or Ultimate), following your keybinds."
description = """
The original author's port of [Better F3 C](https://modrinth.com/mod/better-f3-c) by zhenran (thegrateminecra) ([source](https://github.com/thegrateminecra-source-codes/better-f3-c), MIT) to Horizon, written in Rust. Report problems in this repository.

Vanilla F3+C copies your location as a long `/execute in ... run tp @s ...` command. This mod lets you pick the format instead: Basic (`123 64 456`), Advanced (`123 64 456 -90.00 0.00`), TP command (`/tp @s 123 64 456`), or Ultimate (the full `/execute in ... run tp @s ...` form at two decimals).

It follows the game's own bindings — Copy Location and Copy Data in Options → Controls → Debug, chorded with the Debug Modifier Key (default F3+C and F3+I) — and copies nothing under Reduced Debug Info. Each copy shows a `Copied: …` action-bar line. Pick the format in Options → Mods, or by hand-editing `config/betterf3c.json` (`copyMode`); a readable file decides over the setting.

Exact build only: native mixins pin this release to Horizon Nightly 2026-12-30 (`66610a2`) on Minecraft 26.4.1; native source is built locally by the launcher against that SDK. Client-only; servers don't need it, and nothing is sent to them. Some servers may still disallow debug-screen tooling or flag it — check the server's rules first.

Differences from the Java mod are listed in the repository README.
"""
authors = ["zhenran"]
owners = ["Zhen-ran"]
owner_ids = [173605242]
license = "MIT"
source = "https://github.com/Zhen-ran/horizon-betterf3c"
icon = "icons/betterf3c.png"
categories = ["utility"]
tags = ["f3", "debug", "hud", "port"]

[[versions]]
version = "26.3.0"
published = "2026-12-31"
game = "26.4.1"
file = "betterf3c.hmod"
sha256 = "d295206a8622e560a386f23884ac3843b8ed41f032131fff7fe153091fcf2fe0"
changelog = "First Horizon port: configurable F3+C copy formats following the live debug keybinds, with the vanilla [Debug] chat line and hold-crash suppressed by two small native mixins. Exact build: Nightly 2026-12-30 (66610a2), Minecraft 26.4.1."
```

Also in the pull request: `icons/betterf3c.png` (the repo-root `icon.png`, 64×64),
and an agent-use disclosure the way the target repository's `AGENTS.md` asks for
(read it at submit time).
