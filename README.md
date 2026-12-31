# Better F3 C (Horizon port)

A small client mod for Horizon. Vanilla F3+C copies your location as a long
`/execute in ... run tp @s ...` command. Better F3 C lets you pick a shorter format
instead — or keep vanilla's — and copies that.

This is a port of [Better F3 C](https://modrinth.com/mod/better-f3-c) 26.3 by
thegrateminecra, MIT licensed. The first version was written clean-room from the mod's
public page; later fixes (keybind-aware triggering, rounding, the overlay message) were
made after decompiling the original jar to learn which methods it uses, with all Rust
written independently for Horizon. The original authors did not make this port and do
not support it.

## Modes

| Mode | What lands on your clipboard |
|---|---|
| Basic | `123 64 456` |
| Advanced | `123 64 456 -90.00 0.00` (coordinates, then yaw and pitch) |
| TP command | `/tp @s 123 64 456` |
| Ultimate | `/execute in minecraft:overworld run tp @s 123.00 64.00 456.00 -90.00 0.00` |

The integer forms are rounded (`%.0f`, so 456.789 copies as 457). Ultimate is the precise
position and is the same format vanilla itself copies.

## Keys

The mod follows the game's own debug copy bindings — **Copy Location** and **Copy Data**
in Options → Controls → Debug, chorded with the **Debug Modifier Key** (default F3+C and
F3+I). Rebind them there and the mod follows; the old defaults stop working. Holding the
combo keeps re-copying in the selected mode as the key repeats, and an action-bar line
`Copied: <text>` confirms each copy. Under Reduced Debug Info nothing is copied, like
vanilla and the original.

## Multiplayer

Client-only: everything here runs on your machine, nothing is sent to the server, and
servers don't need the mod installed. It only changes what your own F3+C copy puts on
your clipboard and what your debug screen shows you, so it gives no gameplay advantage.
Some servers may still disallow debug-screen tooling or flag it — check the server's
rules before using it there.

## Settings

Options → Mods → Better F3 C → **Copy mode** (Basic is the default).

The original's hand-edited `config/betterf3c.json` still works: if the file is readable,
its `"copyMode"` (`BASIC`, `ADVANCED`, `TP_COMMAND` or `ULTIMATE`) decides — an invalid
value there means Basic, like the original's loader. With no readable file, the setting
above decides. The port never writes that file; the setting is its own saved state.

## Differences from the original

Row IDs below refer to `PORT.md`'s behaviour table.

* **B5 — mode selection surface.** No Mod Menu cycle-button screen; Horizon's settings
  choice instead, with a readable `betterf3c.json` deciding over it and re-read on every
  press (the original loads once and saves from its screen). The json paths were played
  live; choosing a non-default value in the Options UI was not driven in game.
* **B7 — how the trigger is matched.** The original cancels vanilla's debug-key handling
  at its head (both copy bindings, reduced-debug-info guard, crash-timer reset). Horizon
  has no such hook, so this port does the same job in two pieces: a small native mixin
  cancels vanilla's copy actions at the source (see B10), and the key hook matches the
  same live bindings from the event stream. Rebinding in Controls works (played with
  F3+J), C alone never copies, repeats re-copy, and reduced debug info copies nothing
  (played).
* **B8 — rounding is faithful, negatives unplayed.** Integer and float forms use the
  original's `%.0f`/`%.2f` half-up rounding (played, including a .5 round-up). Negative
  coordinates follow the same rule by construction and are rule-tested only.
* **B9 — yaw is raw/unwrapped.** Played exactly at yaw −90.00/pitch 10.00; an accumulated
  yaw past ±180° was not played.
* **B10 — how vanilla's `[Debug]` line is removed.** A native mixin cancels the game's
  own debug-copy actions (both bindings) before they copy or send their chat line, and
  this mod then makes the copy from its key hook — so like the original you get only the
  `Copied: …` overlay, no `[Debug]: Copied location to clipboard` in chat. The mixin
  pins the mod to one exact Horizon build (see API gaps).
* **B11 — dimensions/multiplayer.** Played single-player creative in the overworld only.
  Other dimensions read the same current-level values but were not separately played, and
  no multiplayer session was tested.
* **B12 — safety guard the original hasn't got.** A readable-but-invalid config decides
  Basic (played); non-finite position/rotation reads copy nothing here instead of
  formatting `NaN` like the original would (rule-tested only).
* **B13 — holding the combo no longer crashes.** The original resets vanilla's
  debug-crash timer on every copy; Horizon exposes no reset, so a second small mixin
  suppresses the crash notices while the debug modifier is held. Played: an 11-second
  F3+C hold stayed in game with no crash messages.

## Install

This is a native mod built for one Horizon build (see `PORT.md` for the pin). Put the
`.hmod` in your instance's `horizon-native-mods` folder, enable `betterf3c` in the
launcher, compile through the launcher's native-build step, and allow the native code
when asked. It is client-only; servers don't need it.

## API gaps worth reporting upstream

* **A cancellable debug-key hook.** A hook at the debug-copy handling point (the Java
  world's `KeyboardHandler.handleDebugKeys`, which Fabric mods mix into at HEAD) would
  let a mod own the copy outright: suppress vanilla's chat line, copy on the recreate
  binding without a late overwrite, and reset the hold-crash timer. Draft request:
  "mod API: a cancellable hook for debug key handling (copy location / recreate)".

## Licence

MIT — see `LICENSE`. Port notes and behaviour evidence live in `PORT.md`; `NOTICE` carries
the original's credits.
